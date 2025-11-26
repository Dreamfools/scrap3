use crate::combat_scene::world::components::animations::variants::gem_swap::GemSwapAnimation;
use crate::combat_scene::world::components::animations::variants::pin_to_grid::PinToGridAnimation;
use crate::combat_scene::CombatSceneContext;
use tracing::instrument;
use world_utils::checks::HaltResult;

pub mod gem_swap;
pub mod pin_to_grid;

#[instrument(skip_all, level = "error")]
pub(super) fn update_animation_variants(ctx: &mut CombatSceneContext) -> HaltResult<()> {
    GemSwapAnimation::update(ctx)?;
    PinToGridAnimation::update(ctx)?;

    Ok(())
}
