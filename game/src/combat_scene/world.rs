use std::sync::LazyLock;
use serde::{Deserialize, Serialize};
use world_utils::handler::ComponentHandlerFactory;
use world_utils::serde::SerializableWorld;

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
}