use crate::Registry;
use std::any::Any;

pub trait Scene: Send + Sync + Any {
    fn fixed_update(&mut self, ctx: FixedSceneContext) {
        let _ = (ctx,);
    }

    fn update(&mut self, ctx: SceneContext);
}

#[derive(Debug)]
pub struct GameContext {
    /// Total time since the start of the game in seconds
    pub time: f64,
    /// Delta time since the last frame in seconds
    pub dt: f32,
    /// Current frame number
    pub frame: u64,
    /// Whether the game was just hot-reloaded
    pub just_hot_reloaded: bool,
}

#[derive(Debug)]
pub struct FixedGameContext {
    /// Fixed delta time for fixed updates in seconds
    pub fixed_dt: f32,
    /// Total fixed time since the start of the game in seconds
    pub fixed_time: f64,
    /// Current fixed update step number
    pub step: usize,
    /// Whether the game was just hot-reloaded
    pub just_hot_reloaded: bool,
}

#[derive(Copy, Clone)]
pub struct SceneContext<'a> {
    pub game_context: &'a GameContext,
    pub registry: &'a Registry,
}

#[derive(Copy, Clone)]
pub struct FixedSceneContext<'a> {
    pub game_context: &'a FixedGameContext,
    pub registry: &'a Registry,
}
