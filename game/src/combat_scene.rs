use crate::combat_scene::ui::{board, BoardViewSize};
use crate::combat_scene::world::components::animations::data::AnimationStart;
use crate::combat_scene::world::components::animations::timeline::Timeline;
use crate::combat_scene::world::components::animations::update_animations;
use crate::combat_scene::world::components::animations::variants::pin_to_grid::PinToGridAnimation;
use crate::combat_scene::world::components::board_position::BoardGridPosition;
use crate::combat_scene::world::components::board_view_position::BoardViewPosition;
use crate::combat_scene::world::components::ui_renderable::{BoardRenderable, BoardZOrder};
use crate::combat_scene::world::resources::BoardResource;
use crate::combat_scene::world::rng::GameRng;
use crate::combat_scene::world::stage::InputStage;
use crate::combat_scene::world::CombatState;
use crate::model::settings::board_settings::BoardSettings;
use crate::model::settings::elements_settings::ElementsSettings;
use crate::scene::{GameContext, Scene, SceneContext};
use crate::Registry;
use inline_tweak::tweak;
use itertools::Itertools as _;
use match3::rect_board::RectBoard;
use math::board::CellIndex;
use std::fmt::{Debug, Formatter};
use std::sync::atomic::Ordering;
use tracing::instrument;
use world_utils::checks::{check_unregistered_components, Halt, HaltResult};
use world_utils::serde::SerializableWorld;

mod ui;
mod world;

static HALT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub struct CombatScene {
    pub state: CombatState,
    pub halted: bool,
}

pub struct CombatSceneContext<'a> {
    pub state: &'a mut CombatState,
    pub game_context: &'a GameContext,
    pub registry: &'a Registry,
}

impl Debug for CombatSceneContext<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CombatSceneContext")
            .field("state", &"CombatState { .. }")
            .field("game_context", &self.game_context)
            .field("registry", &"Registry { .. }")
            .finish()
    }
}

impl CombatScene {
    pub fn new(reg: &Registry) -> Self {
        world::init();
        let mut world = SerializableWorld::default();
        let mut rng = GameRng::default();
        let board_settings = reg.singleton::<BoardSettings>();
        let elements_settings = reg.singleton::<ElementsSettings>();

        let mut board = BoardResource::new(RectBoard::from_fn(
            board_settings.size.x as usize,
            board_settings.size.y as usize,
            |_| None,
        ));

        for (i, gem_ent) in board.gem_board.board.iter_mut().enumerate() {
            let pos = board.math.center_at_index(CellIndex(i));
            let element = elements_settings.palette.get(&mut rng.drops);
            let elem_data = &reg[element];

            let grid_pos = board.math.index_to_pos(CellIndex(i));

            *gem_ent = Some(world.spawn((
                BoardGridPosition(grid_pos),
                BoardViewPosition(pos),
                BoardRenderable {
                    size: BoardViewSize::splat(tweak!(0.95)),
                    z_order: BoardZOrder::Gem,
                    flip_y: false,
                    flip_x: false,
                    sprite: elem_data.gem_sprite.clone(),
                },
            )));
        }
        let mut state = CombatState {
            world,
            board,
            rng,
            stage: InputStage::WaitingForInput,
        };

        for gem in state.board.board.iter().flatten().copied().collect_vec() {
            Timeline::play::<PinToGridAnimation>(
                &mut CombatSceneContext {
                    state: &mut state,
                    game_context: &GameContext {
                        time: 0.0,
                        dt: 0.0,
                        frame: 0,
                        just_hot_reloaded: false,
                    },
                    registry: reg,
                },
                gem,
                AnimationStart::Immediate,
                (),
            )
            .expect("Should be able to play pin to grid animation");
        }

        Self {
            state,
            halted: false,
        }
    }

    pub fn halt() {
        HALT.store(true, std::sync::atomic::Ordering::Release);
    }

    pub fn is_halted() -> bool {
        HALT.load(std::sync::atomic::Ordering::Acquire)
    }

    fn with_ctx<'ctx: 'me, 'me, T>(
        &'me mut self,
        ctx: SceneContext<'ctx>,
        cb: impl for<'c> FnOnce(&'c mut CombatSceneContext<'c>) -> T,
    ) -> T {
        let mut scene_ctx = CombatSceneContext {
            state: &mut self.state,
            game_context: ctx.game_context,
            registry: ctx.registry,
        };
        cb(&mut scene_ctx)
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
            InputStage::update(ctx)?;

            update_animations(ctx)?;

            Ok(())
        })?;

        Ok(())
    }

    #[instrument(skip_all, level = "error")]
    fn render(&mut self, ctx: SceneContext) {
        self.with_ctx(ctx, |ctx| {
            // TODO: render systems
            yakui_macroquad::start();

            yakui::center(|| {
                if let Err(err) = board(ctx).into_inner() {
                    tracing::error!("{}", err);
                    HALT.store(true, Ordering::Relaxed);
                }
            });

            yakui_macroquad::finish();

            yakui_macroquad::draw();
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
