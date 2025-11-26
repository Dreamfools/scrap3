use crate::combat_scene::ui::BoardViewPos;
use crate::combat_scene::world::components::animations::data::{
    AnimationData, AnimationId, AnimationTag,
};
use crate::combat_scene::world::components::animations::single_target::SingleTargetAnimation;
use crate::combat_scene::world::components::animations::AnimationComponent;
use crate::combat_scene::world::components::board_view_position::BoardViewPosition;
use crate::combat_scene::CombatSceneContext;
use glam::{FloatExt as _, Vec2};
use hecs::Entity;
use inline_tweak::tweak;
use math::board::GridPos;
use serde::{Deserialize, Serialize};
use tracing::instrument;
use world_utils::checks::HaltResult;
use world_utils::component;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GemSwapAnimation {
    source: Vec2,
    target: Vec2,
    flip: bool,
}

component!(GemSwapAnimation);

impl AnimationComponent for GemSwapAnimation {
    /// Parameters: source position, target position, flip
    type Params = (GridPos, GridPos, bool);

    fn init(
        ctx: &mut CombatSceneContext,
        owner: Entity,
        id: AnimationId,
        params: Self::Params,
    ) -> AnimationData {
        let distance = ctx.state.board.math.grid_distance(params.0, params.1) as f32 / tweak!(12.5);
        let mut data = AnimationData::new(id, distance);
        data.tags.push(AnimationTag::Movement);
        data.unique_tags.push(AnimationTag::Movement);

        let bm = &ctx.state.board.math;

        let source_pos = Vec2::from(bm.center_at_pos(params.0).to_array());
        let target_pos = Vec2::from(bm.center_at_pos(params.1).to_array());
        let flip = params.2;

        ctx.state.world.spawn((
            GemSwapAnimation {
                source: source_pos,
                target: target_pos,
                flip,
            },
            SingleTargetAnimation::new(id, owner),
        ));

        data
    }
}

impl GemSwapAnimation {
    #[instrument(skip_all, level = "error")]
    pub(super) fn update(ctx: &mut CombatSceneContext) -> HaltResult<()> {
        let mut view = ctx.state.world.view::<&mut BoardViewPosition>();
        for (_, (swap, anim)) in ctx
            .state
            .world
            .query::<(&GemSwapAnimation, &SingleTargetAnimation)>()
            .into_iter()
        {
            if !anim.playing() {
                continue;
            }
            let Some(view) = view.get_mut(anim.target) else {
                tracing::warn!(
                    ?anim.target,
                    "GemSwapAnimation: Target entity missing BoardViewPosition"
                );
                continue;
            };

            // let p = anim.progress.get();
            // view.0 = BoardViewPos::new(
            //     swap.source.x.lerp(swap.target.x, p),
            //     swap.source.y.lerp(swap.target.y, p),
            // );
            // continue;

            let bulge = ctx.state.board.math.cell_height() * tweak!(0.7)
                / swap.source.distance(swap.target);

            let (center, radius) =
                math::arc::arc_center_radius(swap.source, swap.target, bulge, swap.flip);

            let progress = anim.progress.get();
            let (start_angle, end_angle) =
                math::arc::arc_angles(center, radius, bulge, swap.source, swap.target, swap.flip);

            let progress = if swap.flip { 1.0 - progress } else { progress };
            let t = start_angle.lerp(end_angle, progress);
            let pos = Vec2::from_angle(t) * radius + center;
            view.0 = BoardViewPos::new(pos.x, pos.y);
        }

        Ok(())
    }
}
