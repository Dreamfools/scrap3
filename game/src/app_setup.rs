use color_backtrace::{BacktracePrinter, default_output_stream};
use macroquad::color::RED;
use macroquad::miniquad::window::clipboard_set;
use macroquad::prelude::{clear_background, set_panic_handler};
use macroquad::window::next_frame;
use std::fs;
use std::fs::File;
use std::io::Write as _;
use std::sync::OnceLock;
use tracing_log::LogTracer;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::{FromEnvError, LevelFilter};
use tracing_subscriber::layer::SubscriberExt as _;

#[cfg(target_arch = "wasm32")]
mod quad_log;

#[cfg(target_arch = "wasm32")]
mod wasm_panic_handler;

#[cfg(target_family = "wasm")]
unsafe extern "C" {
    fn __wasm_call_ctors();
}

static PANIC_INFO: OnceLock<String> = OnceLock::new();

pub fn do_setup() {
    #[cfg(target_family = "wasm")]
    unsafe {
        __wasm_call_ctors();
    }

    let is_on_desktop = cfg!(not(target_arch = "wasm32"));
    let is_wasm = cfg!(target_arch = "wasm32");

    if !is_wasm && std::env::var("RUST_BACKTRACE").is_err() {
        unsafe {
            std::env::set_var("RUST_BACKTRACE", "1");
        }
    }
    #[cfg(all(
        debug_assertions,
        target_os = "linux",
        feature = "backtrace-on-stack-overflow"
    ))]
    unsafe {
        backtrace_on_stack_overflow::enable();
    }

    let log_text = if is_on_desktop {
        "Use the button above to copy the full error log to clipboard\nAlternatively, check the crash.log file in the game directory"
    } else {
        "Use the button above to copy the full error log to clipboard"
    };

    let user_display_panic: &'static str = Box::leak(Box::new(format!(
        "Something gone extremely wrong.\n\n\
            {} ({}) had a problem and crashed.\n\n\
            {}\n\n\
            If you'd like, you can help us diagnose the problem!\n\
            Please feel free to inform us about this error.\n\n\
            - Open an issue on GitHub: https://github.com/Dreamfools/rgl/issues\n\
            - Join support server: https://discord.gg/55dYrPq5Q3\n\
            We take privacy very seriously - we don't perform any automated error collection.\n\
            In order to improve the software, we rely on users like you to submit reports.\n\n\
            ",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        log_text
    )))
    .as_str();

    #[cfg(not(target_arch = "wasm32"))]
    set_panic_handler(move |msg, backtrace| async move {
        #[allow(clippy::infinite_loop)]
        loop {
            clear_background(RED);

            if macroquad::ui::root_ui().button(None, "Copy error log to clipboard") {
                match PANIC_INFO.get() {
                    None => clipboard_set(&format!("{msg}\n\n{backtrace}")),
                    Some(text) => {
                        clipboard_set(text);
                    }
                }
            }

            for line in user_display_panic.lines() {
                macroquad::ui::root_ui().label(None, line);
            }
            next_frame().await;
        }
    });

    let macroquad_hook = std::panic::take_hook();

    std::panic::set_hook(Box::new(move |info| {
        let handler = BacktracePrinter::new().add_frame_filter(Box::new(|frame| {
            frame.retain(|frame| {
                if frame.name.as_ref().is_some_and(|name| {
                    name.starts_with("core::ops::function::FnOnce::call_once")
                        || name.starts_with("core::panicking::panic_display")
                        || name.starts_with("core::option::expect_failed")
                        || name.starts_with("core::panicking::assert_failed_inner")
                        || name.starts_with("core::panicking::assert_failed")
                }) {
                    return false;
                }
                true
            });
        }));

        tracing::error!("Panic occurred. See crash.log for details.");

        let panic_header = format!(
            "Something gone extremely wrong.\n\n\
            {} had a problem and crashed.\n\n\
            If you'd like, you can help us diagnose the problem! Please feel free to send us this text.\n\n\
            - Open an issue on GitHub: https://github.com/Dreamfools/rgl/issues\n\
            - Join support server: https://discord.gg/55dYrPq5Q3\n\
            We take privacy very seriously - we don't perform any automated error collection. In order to improve the software, we rely on users like you to submit reports.\n\n\
            ========================================\n\n\
            Application version: {}\n\
            Operating System: {}\n\
            Architecture: {}\n\n\
            ========================================\n\n\
            ",
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH,
        );

        let mut panic_bytes: Vec<u8> = Vec::new();
        let mut writer = termcolor::NoColor::new(&mut panic_bytes);
        writer.write_all(panic_header.as_bytes()).unwrap();
        handler.print_panic_info(info, &mut writer).unwrap();

        let panic_str = String::from_utf8_lossy(&panic_bytes);

        if is_on_desktop {
            fs_err::write("crash.log", panic_str.as_bytes()).expect("Failed to write crash log");
        }

        let stream = default_output_stream();
        let mut lock = stream.lock();
        handler.print_panic_info(info, &mut lock).unwrap();

        let _ = PANIC_INFO.set(panic_str.to_string());

        #[cfg(target_arch = "wasm32")]
        wasm_panic_handler::show_panic_message(&user_display_panic, &panic_str);

        macroquad_hook(info);
    }));

    let mut from_env_error = None::<FromEnvError>;

    let default_level = LevelFilter::INFO;

    let default_env_directive = if cfg!(debug_assertions) {
        "game=debug,world_utils=debug,assets_manager=warn,info"
    } else {
        "info"
    };

    if is_wasm {
        // let subscriber = tracing_subscriber::Registry::default()
        //     .with(
        //         tracing_subscriber::fmt::Layer::default()
        //             .without_time()
        //             .pretty(),
        //     )
        //     .with(env_filter);
        //
        // tracing::subscriber::set_global_default(subscriber).unwrap();
        #[cfg(target_arch = "wasm32")]
        {
            let log = quad_log::QuadLog::default();
            let subscriber = tracing_subscriber::Registry::default()
                .with(
                    tracing_subscriber::fmt::Layer::default()
                        .without_time()
                        .json()
                        .with_current_span(false)
                        .with_writer(log),
                )
                .with(
                    EnvFilter::builder()
                        .with_default_directive(default_level.into())
                        .parse(default_env_directive)
                        .unwrap(),
                );

            tracing::subscriber::set_global_default(subscriber).unwrap();

            LogTracer::init().expect("Should be able to set log tracer");
        }
    } else {
        let env_filter = match EnvFilter::builder()
            .with_default_directive(default_level.into())
            .try_from_env()
        {
            Ok(filter) => filter,
            Err(err) => {
                from_env_error = Some(err);
                EnvFilter::builder()
                    .with_default_directive(default_level.into())
                    .parse(default_env_directive)
                    .unwrap()
            }
        };

        let log = if is_on_desktop {
            if fs::exists("game.log").expect("Failed to check if log file exists") {
                fs::rename("game.log", "game.previous.log").expect("Failed to rename log file");
            }
            let log = File::create("game.log").expect("Failed to create log file");

            Some(
                tracing_subscriber::fmt::layer()
                    .json()
                    .with_current_span(false)
                    .with_ansi(false)
                    .with_writer(log),
            )
        } else {
            None
        };

        #[cfg(debug_assertions)]
        let fmt = tracing_subscriber::fmt::Layer::default().pretty();
        #[cfg(not(debug_assertions))]
        let fmt = tracing_subscriber::fmt::Layer::default()
            .json()
            .with_current_span(false);

        let subscriber = tracing_subscriber::Registry::default()
            .with(fmt)
            .with(log)
            .with(env_filter);
        tracing::subscriber::set_global_default(subscriber).unwrap();

        LogTracer::init().expect("Should be able to set log tracer");
    }

    if let Some(err) = from_env_error {
        tracing::error!(
            error = ?err,
            default_directive = default_env_directive,
            "Env log filter directive is unset or invalid, using the default directive.",
        );
    }
}
