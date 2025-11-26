use crate::combat_scene::world::components::animations::data::{
    AnimationData, AnimationId, AnimationTag,
};
use crate::combat_scene::world::components::animations::single_target::SingleTargetAnimation;
use crate::combat_scene::world::components::animations::AnimationComponent;
use crate::combat_scene::world::components::board_position::BoardGridPosition;
use crate::combat_scene::world::components::board_view_position::BoardViewPosition;
use crate::combat_scene::CombatSceneContext;
use hecs::Entity;
use inline_tweak::tweak;
use serde::{Deserialize, Serialize};
use tracing::instrument;
use world_utils::checks::HaltResult;
use world_utils::component;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PinToGridAnimation;

component!(PinToGridAnimation);

impl AnimationComponent for PinToGridAnimation {
    type Params = ();

    fn init(
        ctx: &mut CombatSceneContext,
        owner: Entity,
        id: AnimationId,
        _: Self::Params,
    ) -> AnimationData {
        let mut data = AnimationData::new(id, tweak!(0.0));
        data.tags.push(AnimationTag::Movement);
        data.unique_tags.push(AnimationTag::Movement);
        data.persisted = true;
        data.looping = true;

        ctx.state
            .world
            .spawn((PinToGridAnimation, SingleTargetAnimation::new(id, owner)));

        data
    }
}

impl PinToGridAnimation {
    #[instrument(skip_all, level = "error")]
    pub(super) fn update(ctx: &mut CombatSceneContext) -> HaltResult<()> {
        let mut view = ctx
            .state
            .world
            .view::<(&BoardGridPosition, &mut BoardViewPosition)>();
        for (_, (_, anim)) in ctx
            .state
            .world
            .query::<(&PinToGridAnimation, &SingleTargetAnimation)>()
            .into_iter()
        {
            if !anim.playing() {
                continue;
            }
            let Some((grid, view)) = view.get_mut(anim.target) else {
                tracing::warn!(
                    ?anim.target,
                    "PinToGridAnimation: Target entity missing BoardGridPosition or BoardViewPosition"
                );
                continue;
            };
            view.0 = ctx.state.board.math.center_at_pos(grid.0);
        }
        Ok(())
    }
}
