//! The PC app's window. Everything it does lives in the engine (`lib.rs`); this file
//! starts the engine on a small background runtime and shows what it says.

// No console window behind the app on Windows, in a release build
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use deck_app::{ui, Engine, ObsChoice, Options, View};
use slint::ComponentHandle;

/// Draws a new view on the window's thread; the engine's thread hands views to it.
type Redraw = Box<dyn FnMut(View)>;

thread_local! {
    static REDRAW: RefCell<Option<Redraw>> = const { RefCell::new(None) };
}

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
            // Started with Windows: open in the tray, window closed (main reads it)
            "--tray" => {}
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
    // Windows that float on top open without taking the focus (module 77)
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("software".into())
        .with_winit_window_attributes_hook(|attributes| {
            if deck_app::floats::making_quiet() {
                attributes.with_active(false)
            } else {
                // The main window draws its own bar (plan 6.6): keep Windows' shadow
                #[cfg(windows)]
                let attributes = {
                    use slint::winit_030::winit::platform::windows::WindowAttributesExtWindows;
                    attributes.with_undecorated_shadow(true)
                };
                attributes
            }
        })
        .select()?;
    let window = ui::window()?;
    // The top bar moves, snaps and resizes the window as Windows' own does (plan 6.6)
    let _bar = ui::keep_bar(&window);

    // The engine runs on two small threads; the window keeps the main one
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("engine")
        .enable_all()
        .build()
        .map_err(|error| slint::PlatformError::Other(error.to_string()))?;
    let started = asked().and_then(|asked| {
        #[cfg(windows)]
        let laptop: Arc<dyn deck_core::laptop::Laptop> = Arc::new(deck_app::laptop::WindowsLaptop);
        #[cfg(not(windows))]
        let laptop: Arc<dyn deck_core::laptop::Laptop> = Arc::new(deck_core::laptop::NotYet);
        let mut options = Options::for_this_pc(laptop);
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
    ui::connect(&window, &engine);
    // The panel inside OBS, on 127.0.0.1 only. If its port is taken, the app runs without it.
    if let Ok(key) = deck_app::panel::key_in(engine.folder()) {
        let panel_engine = engine.clone();
        runtime.spawn(async move {
            let at = ("127.0.0.1", deck_app::panel::PORT);
            if let Ok(listener) = tokio::net::TcpListener::bind(at).await {
                deck_app::panel::serve(panel_engine, listener, key).await;
            }
        });
    }
    // Ctrl+Alt+P runs Panic from any app, window or not
    #[cfg(windows)]
    deck_app::shortcuts::connect(&engine, &deck_app::shortcuts::WindowsShortcuts);

    // What the engine says, drawn as it changes
    let latest: Rc<RefCell<View>> = Rc::new(RefCell::new(engine.snapshot()));
    ui::show(&window, &latest.borrow());
    let floats = Rc::new(deck_app::floats::Floats::new(engine.clone()));
    floats.show(&latest.borrow());
    // Only when something changed: the window sleeps while nothing does (plan 6.39). At
    // most 20 times a second, so a burst of changes is drawn once.
    let drawing = latest.clone();
    let floating = floats.clone();
    let shown = window.as_weak();
    REDRAW.with(|redraw| {
        *redraw.borrow_mut() = Some(Box::new(move |view: View| {
            if let Some(window) = shown.upgrade() {
                ui::show(&window, &view);
                floating.show(&view);
                *drawing.borrow_mut() = view;
            }
        }));
    });
    let mut view = engine.view();
    runtime.spawn(async move {
        while view.changed().await.is_ok() {
            let now = view.borrow_and_update().clone();
            let sent = slint::invoke_from_event_loop(move || {
                REDRAW.with(|redraw| {
                    if let Some(draw) = redraw.borrow_mut().as_mut() {
                        draw(now);
                    }
                });
            });
            if sent.is_err() {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
    });
    // Time on air ticks once a second while live
    let ticking = latest.clone();
    let clock_window = window.as_weak();
    let clock = slint::Timer::default();
    clock.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_secs(1),
        move || {
            if let Some(window) = clock_window.upgrade() {
                ui::tick(&window, &ticking.borrow());
            }
        },
    );

    // On Windows the app lives in the tray: closing the window hides it, so phones and
    // Ctrl+Alt+P keep working, and the tray's Quit ends the app.
    #[cfg(windows)]
    let result = {
        use deck_system::tray::{Choice, Tray};
        // A lock, so the tray's thread may hold the window's handle
        let opening = std::sync::Mutex::new(window.as_weak());
        let panicking = engine.clone();
        let undoing = engine.clone();
        let hover = format!("{} {}", deck_core::APP_NAME, deck_core::VERSION);
        let tray = Tray::show(deck_core::APP_NAME, &hover, move |choice| match choice {
            Choice::Panic => panicking.panic(),
            Choice::Undo => undoing.undo(),
            Choice::MiniDeck => undoing.change_settings(|s| s.mini_deck = !s.mini_deck),
            Choice::MicLight => undoing.change_settings(|s| {
                s.mic_light = if s.mic_light == "off" {
                    "always"
                } else {
                    "off"
                }
                .into();
            }),
            Choice::Open => {
                let shown = opening.lock().map(|w| w.clone());
                let _ = shown.map(|w| {
                    w.upgrade_in_event_loop(|window| {
                        let _ = window.show();
                    })
                });
            }
            Choice::Quit => {
                let _ = slint::invoke_from_event_loop(|| {
                    let _ = slint::quit_event_loop();
                });
            }
        });
        match tray {
            // No tray: closing the window quits, as on other computers
            Err(_) => window.run(),
            Ok(tray) => {
                // Closing asks Keep running or Quit, unless the answer was remembered (module 69)
                let closing = window.as_weak();
                let choice = latest.clone();
                window.window().on_close_requested(move || {
                    match choice.borrow().settings.on_close.as_str() {
                        "tray" => {}
                        "quit" => {
                            let _ = slint::quit_event_loop();
                        }
                        _ => {
                            if let Some(window) = closing.upgrade() {
                                window.set_closing(true);
                            }
                            return slint::CloseRequestResponse::KeepWindowShown;
                        }
                    }
                    slint::CloseRequestResponse::HideWindow
                });
                let answering = engine.clone();
                let hiding = window.as_weak();
                window.on_close_answer(move |keep, remember| {
                    if remember {
                        ui::remember_close(&answering, if keep { "tray" } else { "quit" });
                    }
                    if keep {
                        if let Some(window) = hiding.upgrade() {
                            let _ = window.hide();
                        }
                    } else {
                        let _ = slint::quit_event_loop();
                    }
                });
                // While the window is closed, the tray says what needs you (module 69)
                use deck_app::tray_alerts::{new_clip, news, Seen};
                let watching = latest.clone();
                let seen = RefCell::new(Seen::of(&latest.borrow()));
                let hidden = window.as_weak();
                let alerts = slint::Timer::default();
                alerts.start(
                    slint::TimerMode::Repeated,
                    std::time::Duration::from_secs(1),
                    move || {
                        let view = watching.borrow();
                        let said = news(&seen.borrow(), &view);
                        let clip = new_clip(&seen.borrow(), &view);
                        *seen.borrow_mut() = Seen::of(&view);
                        let open = hidden.upgrade().is_some_and(|w| w.window().is_visible());
                        if !open {
                            // A clip first: a warning after it stays the one on screen
                            if let Some((title, words, file)) = clip {
                                tray.alert_file(&title, &words, &file);
                            }
                            for (title, words) in said {
                                tray.alert(&title, &words);
                            }
                        }
                    },
                );
                // Started with Windows: stay in the tray until the tray's Open
                if std::env::args().any(|arg| arg == "--tray") {
                    slint::run_event_loop_until_quit()
                } else {
                    window
                        .show()
                        .and_then(|_| slint::run_event_loop_until_quit())
                }
            }
        }
    };
    #[cfg(not(windows))]
    let result = window.run();
    engine.stop(); // OBS and the stream carry on
    runtime.shutdown_timeout(std::time::Duration::from_secs(1));
    result
}
