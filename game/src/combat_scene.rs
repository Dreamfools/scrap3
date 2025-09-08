use crate::Registry;
use crate::scene::{GameContext, Scene, SceneContext};
use registry::registry::id::{RawId};
use tracing::instrument;
use world_utils::checks::{Halt, HaltResult, check_unregistered_components};
use crate::combat_scene::world::CombatState;

mod world;

static HALT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub struct CombatScene {
    pub state: CombatState,
    pub halted: bool,
}

pub struct GameSceneContext<'a> {
    pub state: &'a mut CombatState,
    pub game_context: &'a GameContext,
    pub registry: &'a Registry,
}

impl CombatScene {
    pub fn new(reg: &Registry) -> Self {
        world::init();
        Self {
            state: CombatState {
                world: Default::default(),
            },
            halted: false,
        }
    }

    pub fn halt() {
        HALT.store(true, std::sync::atomic::Ordering::Release);
    }

    pub fn is_halted() -> bool {
        HALT.load(std::sync::atomic::Ordering::Acquire)
    }

    fn with_ctx(&mut self, ctx: SceneContext, cb: impl FnOnce(&mut GameSceneContext)) {
        let mut scene_ctx = GameSceneContext {
            state: &mut self.state,
            game_context: ctx.game_context,
            registry: ctx.registry,
        };
        cb(&mut scene_ctx);
    }

    fn dump_world(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path =
                std::path::absolute("./world.json").expect("Should be able to get absolute path");

            fs_err::write(&path, serde_json::to_string_pretty(&self.state).unwrap())
                .unwrap_or_else(|e| tracing::error!("Failed to write world state: {}", e));

            tracing::info!("World state dumped to {}", path.display());
        }
    }

    #[instrument(skip_all, level = "error")]
    fn update_systems(&mut self, ctx: SceneContext) -> HaltResult<()> {
        if self.halted {
            return Ok(());
        }

        if ctx.game_context.just_hot_reloaded {
            // TODO: hot-reload systems
        }

        check_unregistered_components(&self.state.world)?;

        self.with_ctx(ctx, |ctx| {
            // TODO: update systems
        });

        Ok(())
    }

    #[instrument(skip_all, level = "error")]
    fn render(&mut self, ctx: SceneContext) {
        self.with_ctx(ctx, |ctx| {
            // TODO: render systems
        });
    }
}

impl Scene for CombatScene {
    #[instrument(skip_all, level = "error")]
    fn update(&mut self, ctx: SceneContext) {
        if !self.halted && Self::is_halted() {
            self.halted = true;
            tracing::error!("{}", Halt::default());
            self.dump_world();
        }

        if !self.halted
            && let Err(err) = self.update_systems(ctx)
        {
            self.halted = true;
            Self::halt();
            tracing::error!("{}", err);
            self.dump_world();
        }

        if macroquad::input::is_key_pressed(macroquad::input::KeyCode::F6) {
            self.dump_world();
        }

        self.render(ctx);
    }
}
