#![allow(dead_code)]

use crate::combat_scene::CombatScene;
use crate::model::ModModel;
use crate::scene::{FixedGameContext, FixedSceneContext, GameContext, Scene, SceneContext};
use assets::cache::load_assets_cache;
use macroquad::prelude::{BLACK, clear_background, get_frame_time, get_time, next_frame, screen_height};
use miette::{Diagnostic, IntoDiagnostic as _, Report};
use registry::registry::reflect_registry::ReflectRegistry;
use std::fmt::Display;
use std::process::exit;
use std::sync::atomic::Ordering;
use inline_tweak::tweak;
use macroquad::input::{is_key_pressed, KeyCode};
use thiserror::Error;
use tracing::{error, error_span};

mod app_setup;
mod combat_scene;
mod model;
mod scene;

#[cfg(target_arch = "wasm32")]
mod getrandom_on_web;

pub type Registry = ReflectRegistry;

static EXIT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[macroquad::main("Roguelike")]
async fn main() {
    app_setup::do_setup();

    if cfg!(all(debug_assertions, not(target_arch = "wasm32"))) {
        let schema = schemars::schema_for!(ModModel);
        let json_str = serde_json::to_string_pretty(&schema)
            .into_diagnostic()
            .unwrap_or_else(|e| exit_on_error(e, "Failed to serialize schema"));
        fs_err::write("./schema.json", json_str)
            .into_diagnostic()
            .unwrap_or_else(|e| exit_on_error(e, "Failed to write schema"));
    }

    while !EXIT.load(Ordering::SeqCst) {
        let mut assets = load_assets_cache::<ModModel>("game/mod")
            .unwrap_or_else(|e| exit_on_error(e, "Failed to load mod"));

        let mut scene: Box<dyn Scene> = Box::new(CombatScene::new(assets.mod_data().registry()));
        let mut ctx = GameContext {
            time: 0.0,
            dt: 0.0,
            frame: 0,
            just_hot_reloaded: false,
        };

        let mut fixed_hot_reloaded = false;

        let mut stepper = utils::stepper::Stepper::new(4, utils::stepper::FPS_60);

        #[allow(clippy::infinite_loop)]
        loop {
            if /*cfg!(debug_assertions) &&*/ is_key_pressed(KeyCode::F5) {
                clear_background(BLACK);
                next_frame().await;
                // Soft restart
                break;
            }

            let just_hot_reloaded = assets.hot_reload().unwrap_or_else(|e| {
                print_error(e, "Hot reloading failed");
                false
            });
            if just_hot_reloaded {
                fixed_hot_reloaded = true;
            }

            ctx.frame += 1;
            ctx.time = get_time();
            ctx.dt = get_frame_time();
            ctx.just_hot_reloaded = just_hot_reloaded;

            let _guard = error_span!(
            "main_loop",
            frame = ctx.frame,
            time = (ctx.time * 10000.0).round() / 10000.0,
            dt = (ctx.dt * 10000.0).round() / 10000.0
        )
                .entered();

            clear_background(BLACK);

            stepper.elapsed(ctx.dt as f64);
            while stepper.update() {
                let ctx = FixedGameContext {
                    fixed_dt: stepper.dt() as f32,
                    fixed_time: stepper.elapsed_time(),
                    step: stepper.elapsed_updates(),
                    just_hot_reloaded: fixed_hot_reloaded,
                };

                scene.fixed_update(FixedSceneContext {
                    game_context: &ctx,
                    registry: assets.mod_data().registry(),
                });
                fixed_hot_reloaded = false;
            }
            
            yakui_macroquad::cfg(|yak| {
                yak.set_scale_factor(screen_height() / tweak!(600.0));
            });


            scene.update(SceneContext {
                game_context: &ctx,
                registry: assets.mod_data().registry(),
            });

            // draw_texture_ex(0, 0, );

            next_frame().await;
        }
    }
}

#[derive(Debug, Error, Diagnostic)]
#[error("{}", .0)]
struct Reporter(String, #[diagnostic_source] Report);
fn print_error(err: Report, context: impl Display) {
    println!("{:?}", Report::from(Reporter(context.to_string(), err)));
}

fn exit_on_error(err: Report, context: impl Display) -> ! {
    if cfg!(target_arch = "wasm32") {
        error!(?err, %context, "Exiting due to error");
        panic!("{context}:\n{err:?}");
    } else {
        print_error(err, context);
        exit(1);
    }
}
