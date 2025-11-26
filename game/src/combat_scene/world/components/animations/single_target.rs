use crate::combat_scene::world::components::animations::data::{AnimationId, AnimationState};
use crate::combat_scene::world::components::animations::timeline::Timeline;
use crate::combat_scene::CombatSceneContext;
use hecs::{CommandBuffer, Entity};
use serde::{Deserialize, Serialize};
use tracing::instrument;
use utils::progress::Progress;
use world_utils::checks::HaltResult;
use world_utils::component;

/// Single target animation component, tracks the state and progress of an animation
/// applied to a single target entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SingleTargetAnimation {
    id: AnimationId,
    pub target: Entity,
    pub state: AnimationState,
    pub progress: Progress,
}

component!(SingleTargetAnimation);

impl SingleTargetAnimation {
    pub fn new(id: AnimationId, target: Entity) -> Self {
        Self {
            id,
            target,
            state: AnimationState::Pending,
            progress: Progress::default(),
        }
    }

    pub fn playing(&self) -> bool {
        self.state == AnimationState::Playing
    }

    #[instrument(skip_all, level = "error")]
    pub(super) fn update(ctx: &mut CombatSceneContext) -> HaltResult<()> {
        let state_view = ctx.state.world.view::<&Timeline>();
        let mut commands = CommandBuffer::new();

        for (ent, anim) in ctx
            .state
            .world
            .query::<&mut SingleTargetAnimation>()
            .into_iter()
        {
            let Some(target_state) = state_view.get(anim.target) else {
                // target entity is missing or no longer has animation state, despawn the animation
                commands.despawn(ent);
                continue;
            };
            let Some((state, data)) = target_state.find(anim.id) else {
                // animation no longer present in timeline, despawn the animation
                commands.despawn(ent);
                continue;
            };
            anim.state = state;
            anim.progress = data.progress;
        }

        drop(state_view);

        commands.run_on(&mut ctx.state.world.0);

        Ok(())
    }
}
