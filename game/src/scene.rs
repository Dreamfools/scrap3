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
    pub time: f64,
    pub dt: f32,
    pub frame: u64,
    pub just_hot_reloaded: bool,
}

#[derive(Debug)]
pub struct FixedGameContext {
    pub fixed_dt: f32,
    pub fixed_time: f64,
    pub step: usize,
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
