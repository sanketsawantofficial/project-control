//! The PC app's window. Everything it does lives in the engine (`lib.rs`); this file
//! starts the engine on a small background runtime and shows what it says.

// No console window behind the app on Windows, in a release build
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Arc;

use deck_app::{Engine, ObsChoice, Options, View};
use deck_core::laptop::NotYet;

slint::include_modules!();

/// What the command line asked for.
struct Asked {
    practice: bool,
    obs_port: Option<u16>,
    obs_settings: Option<PathBuf>,
}

fn asked() -> Result<Asked, String> {
    let mut asked = Asked {
        practice: false,
        obs_port: None,
        obs_settings: None,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            // The stand-in OBS: try the app without OBS
            "--practice" | "--fake-obs" => asked.practice = true,
            "--obs-port" => {
                let port = args.next().and_then(|port| port.parse().ok());
                asked.obs_port = Some(port.ok_or("--obs-port needs a port, like 4455")?);
            }
            // OBS's settings file, for a portable OBS
            "--obs-settings" => {
                asked.obs_settings = Some(args.next().ok_or("--obs-settings needs a file")?.into());
            }
            other => return Err(format!("Unknown option {other}")),
        }
    }
    Ok(asked)
}

fn main() -> Result<(), slint::PlatformError> {
    if std::env::args().any(|arg| arg == "--version") {
        println!("{} {}", deck_core::APP_NAME, deck_core::VERSION);
        return Ok(());
    }
    let window = AppWindow::new()?;
    window.set_app_name(deck_core::APP_NAME.into());
    window.set_version(deck_core::VERSION.into());

    // The engine runs on two small threads; the window keeps the main one
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("engine")
        .enable_all()
        .build()
        .map_err(|error| slint::PlatformError::Other(error.to_string()))?;
    let started = asked().and_then(|asked| {
        let mut options = Options::for_this_pc(Arc::new(NotYet));
        options.obs = if asked.practice {
            ObsChoice::StandIn
        } else {
            ObsChoice::ThisPc {
                port: asked.obs_port,
                password: None,
                settings_file: asked.obs_settings,
            }
        };
        runtime
            .block_on(Engine::start(options))
            .map_err(|error| format!("The app couldn't start: {error}"))
    });
    let engine = match started {
        Ok(engine) => engine,
        Err(problem) => {
            window.set_problem(problem.into());
            return window.run();
        }
    };

    // Buttons
    let doing = engine.clone();
    window.on_panic(move || doing.panic());
    let doing = engine.clone();
    window.on_undo(move || doing.undo());

    // What the engine says, drawn as it changes
    let weak = window.as_weak();
    let mut view = engine.view();
    runtime.spawn(async move {
        loop {
            let now = view.borrow_and_update().clone();
            let shown = weak.clone();
            if shown
                .upgrade_in_event_loop(move |window| show(&window, &now))
                .is_err()
            {
                return; // the window is gone
            }
            if view.changed().await.is_err() {
                return;
            }
        }
    });

    let result = window.run();
    engine.stop(); // OBS and the stream carry on
    runtime.shutdown_timeout(std::time::Duration::from_secs(1));
    result
}

fn show(window: &AppWindow, view: &View) {
    window.set_obs_words(view.obs.words.as_str().into());
    window.set_obs_connected(view.obs.connected);
    let connected = view.phones.iter().filter(|phone| phone.connected).count();
    let phones = match (view.phones.len(), connected) {
        (0, _) => "No phone paired yet".to_string(),
        (paired, 0) => format!("{paired} paired, none connected now"),
        (paired, connected) => format!("{connected} of {paired} connected"),
    };
    window.set_phones_words(phones.into());
    window.set_can_undo(view.state["canUndo"] == true);
    if let Some(toast) = &view.toast {
        window.set_toast(toast.text.as_str().into());
    }
    if let Some(problem) = &view.problem {
        window.set_problem(problem.as_str().into());
    }
}
