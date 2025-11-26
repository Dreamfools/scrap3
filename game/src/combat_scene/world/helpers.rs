use crate::combat_scene::world::components::animations::data::AnimationStart;
use crate::combat_scene::world::components::animations::timeline::Timeline;
use crate::combat_scene::world::components::animations::variants::gem_swap::GemSwapAnimation;
use crate::combat_scene::world::components::board_position::BoardGridPosition;
use crate::combat_scene::CombatSceneContext;
use hecs::Entity;
use math::board::CellIndex;
use ndshape::Shape as _;
use world_utils::checks::HaltResult;
use world_utils::halt;

pub fn world_gem_move(
    ctx: &mut CombatSceneContext,
    gem: Option<Entity>,
    from: CellIndex,
    to: CellIndex,
    flip: bool,
) -> HaltResult<()> {
    let Some(gem) = gem else {
        return Ok(());
    };
    let Ok(mut q) = ctx.state.world.query_one::<&mut BoardGridPosition>(gem) else {
        halt!("Tried to move a gem that has missing entity associated with it");
    };
    let Some(grid) = q.get() else {
        halt!("Tried to move a gem that doesn't have required components");
    };
    let shape = ctx.state.board.shape.clone();
    let [to_x, to_y] = shape.delinearize(to.0);
    grid.0.x = to_x as u32;
    grid.0.y = to_y as u32;
    let gm = &ctx.state.board.math;
    let from_pos = gm.index_to_pos(from);
    let to_pos = gm.index_to_pos(to);

    drop(q);

    Timeline::play::<GemSwapAnimation>(
        ctx,
        gem,
        AnimationStart::Immediate,
        (from_pos, to_pos, flip),
    )?;
    Ok(())
    // view.0 = state.board.math.center_at_index(to);
}
