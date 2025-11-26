use crate::combat_scene::world::resources::BoardResource;
use crate::combat_scene::world::rng::GameRng;
use crate::combat_scene::world::stage::InputStage;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
use world_utils::handler::ComponentHandlerFactory;
use world_utils::serde::SerializableWorld;

pub mod components;
pub mod helpers;
pub mod resources;
pub mod rng;
pub mod stage;
pub mod user_input;

static INIT: LazyLock<()> = LazyLock::new(|| {
    world_utils::registry::KnownComponents::init(|r| {
        for comp in inventory::iter::<ComponentHandlerFactory> {
            let handler = comp.0();
            r.register_handler(handler);
        }
    });
});

pub fn init() {
    // Initialize the static variable
    LazyLock::force(&INIT);
}

#[derive(Serialize, Deserialize)]
pub struct CombatState {
    pub world: SerializableWorld,
    pub board: BoardResource,
    pub rng: GameRng,
    pub stage: InputStage,
}
