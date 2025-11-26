use crate::combat_scene::world::components::animations::data::{
    AnimationData, AnimationId, AnimationStart, AnimationState,
};
use crate::combat_scene::world::components::animations::AnimationComponent;
use crate::combat_scene::CombatSceneContext;
use hecs::Entity;
use itertools::Itertools as _;
use serde::{Deserialize, Serialize};
use tracing::instrument;
use world_utils::checks::HaltResult;
use world_utils::{component, halt};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Timeline {
    /// Currently playing animations
    pub playing: Vec<AnimationData>,
    /// Pending animations to be started at specific times (time, animation)
    pub pending: Vec<(f64, AnimationData)>,
    /// Storage for persisted animations that are currently suspended due to
    /// conflicting animations playing
    pub suspended: Vec<AnimationData>,
}

component!(Timeline);

impl Timeline {
    pub fn find(&self, id: AnimationId) -> Option<(AnimationState, &AnimationData)> {
        if let Some(anim) = self.playing.iter().find(|a| a.id() == id) {
            Some((AnimationState::Playing, anim))
        } else if let Some((_, anim)) = self.pending.iter().find(|(_, a)| a.id() == id) {
            Some((AnimationState::Pending, anim))
        } else if let Some(anim) = self.suspended.iter().find(|a| a.id() == id) {
            Some((AnimationState::Suspended, anim))
        } else {
            None
        }
    }
}

impl Timeline {
    #[allow(clippy::needless_pass_by_value)]
    pub fn play<T: AnimationComponent>(
        ctx: &mut CombatSceneContext,
        entity: Entity,
        start: AnimationStart,
        params: T::Params,
    ) -> HaltResult<AnimationId> {
        let Ok(ent) = ctx.state.world.entity(entity) else {
            halt!("Tried to play animation on missing entity");
        };

        if !ent.has::<Timeline>() {
            ctx.state
                .world
                .insert_one(
                    entity,
                    Timeline {
                        playing: Vec::new(),
                        pending: Vec::new(),
                        suspended: Vec::new(),
                    },
                )
                .expect("Failed to insert AnimationState component");
        }

        let id = AnimationId::next();

        let animation = T::init(ctx, entity, id, params);

        let mut state = ctx
            .state
            .world
            .query_one::<&mut Timeline>(entity)
            .expect("Animation state was inserted just above");
        let state = state
            .get()
            .expect("Animation state was inserted just above");

        let now = ctx.game_context.time;
        match start {
            AnimationStart::Immediate => {
                state.play_immediate(animation);
            }
            AnimationStart::AfterDelay(delay) => {
                state.pending.push((now + delay as f64, animation));
            }
            AnimationStart::AfterAnimation(anim_id) => {
                let delay = state
                    .playing
                    .iter()
                    .find(|a| a.id() == anim_id)
                    .map(|a| a.remaining_time() as f64);
                let delay = if let Some(delay) = delay {
                    delay
                } else {
                    state.pending.iter()
                        .find(|(_, a)| a.id() == anim_id)
                        .map_or_else(|| {
                            tracing::warn!("Tried to start animation after missing animation {:?}, starting immediately instead", anim_id);
                            0.0
                        },|(t, a)| t - now + a.remaining_time() as f64)
                };
                state.pending.push((now + delay, animation));
            }
        }

        Ok(id)
    }

    /// Plays an animation immediately, handling conflicts with currently
    /// playing animations
    ///
    /// Doesn't modify properties of the animation (e.g. progress)
    fn play_immediate(&mut self, animation: AnimationData) {
        for anim in self
            .playing
            .extract_if(.., |anim| anim.conflicts_with(&animation))
        {
            if anim.persisted {
                self.suspended.push(anim);
            } else {
                // Non-persisted animations are simply dropped
            }
        }

        self.playing.push(animation);
    }

    #[instrument(skip_all, level = "error")]
    pub(super) fn update(ctx: &mut CombatSceneContext) -> HaltResult<()> {
        for (_, state) in ctx.state.world.query_mut::<&mut Timeline>() {
            let len = state.playing.len();
            // remove completed animations (each animation will have one frame at 100% progress)
            // restart looping animations
            // progress animations
            state.playing.retain_mut(|anim| {
                if anim.progress.done() {
                    if anim.looping {
                        anim.progress.reset();
                        // looping animations are progressed immediately after reset
                    } else {
                        return false;
                    }
                }

                // looping animations with 0 duration should not progress
                if anim.duration == 0.0 && anim.looping {
                    return true;
                }

                anim.progress.elapsed(anim.duration, ctx.game_context.dt);

                true
            });

            let any_removed = len != state.playing.len();

            // start pending animations whose time has come
            for (_, anim) in state
                .pending
                .extract_if(.., |(start_at, _)| ctx.game_context.time >= *start_at)
                .collect_vec()
            {
                // pending animations are not progressed on the first frame
                state.play_immediate(anim);
            }

            // resume suspended animations if there are no conflicts
            if any_removed {
                let to_resume = state
                    .suspended
                    .extract_if(.., |anim| {
                        for playing in &state.playing {
                            if playing.conflicts_with(anim) {
                                return false;
                            }
                        }
                        true
                    })
                    .collect_vec();
                for anim in to_resume {
                    if cfg!(debug_assertions) {
                        let expected_len = state.playing.len() + 1;
                        state.play_immediate(anim);
                        if state.playing.len() != expected_len {
                            halt!(
                                "Resuming the suspended animation(s) caused some other animation to be suspended, this should not happen"
                            );
                        }
                    } else {
                        state.playing.push(anim);
                    }
                }
            }
        }

        Ok(())
    }
}
