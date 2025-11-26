use crate::combat_scene::world::components::animations::data::{AnimationData, AnimationId};
use crate::combat_scene::world::components::animations::single_target::SingleTargetAnimation;
use crate::combat_scene::world::components::animations::timeline::Timeline;
use crate::combat_scene::world::components::animations::variants::update_animation_variants;
use crate::combat_scene::CombatSceneContext;
use hecs::Entity;
use tracing::instrument;
use world_utils::checks::HaltResult;

pub mod data;
pub mod single_target;
pub mod timeline;

pub mod variants;

#[instrument(skip_all, level = "error")]

pub fn update_animations(ctx: &mut CombatSceneContext) -> HaltResult<()> {
    Timeline::update(ctx)?;

    SingleTargetAnimation::update(ctx)?;

    update_animation_variants(ctx)?;
    Ok(())
}

pub trait AnimationComponent {
    type Params;

    /// Initializes a new animation entity, with the given owner and parameters
    fn init(
        ctx: &mut CombatSceneContext,
        owner: Entity,
        id: AnimationId,
        params: Self::Params,
    ) -> AnimationData;
}
