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
    // One copy at a time: opening the app again brings the running copy forward
    let running = match deck_app::one_copy::claim(deck_app::one_copy::PORT) {
        deck_app::one_copy::Claim::Other => return Ok(()),
        deck_app::one_copy::Claim::First(listener) => Some(listener),
        deck_app::one_copy::Claim::Unknown => None,
    };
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
    // Whether this PC had a deck before this start: then a new version is an update (plan 6.94)
    let had_deck = deck_core::store::app_folder()
        .join(deck_core::store::DECK_FILE)
        .exists();
    // The top bar moves, snaps and resizes the window as Windows' own does (plan 6.6)
    let _bar = ui::keep_bar(&window);

    // The engine runs on two small threads; the window keeps the main one
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("engine")
        .enable_all()
        .build()
        .map_err(|error| slint::PlatformError::Other(error.to_string()))?;
    // The window's thread can start work on them too: a press that does never closes the
    // app (beta.10's hand test: seven buttons did)
    let _inside = runtime.enter();
    let started = asked().and_then(|asked| {
        #[cfg(windows)]
        let laptop: Arc<dyn deck_core::laptop::Laptop> = Arc::new(deck_app::laptop::WindowsLaptop);
        #[cfg(not(windows))]
        let laptop: Arc<dyn deck_core::laptop::Laptop> = Arc::new(deck_core::laptop::NotYet);
        let mut options = Options::for_this_pc(laptop);
        // What went wrong, kept for an opt-in report on the next start (plan 10.3)
        deck_app::crash::install(options.folder.clone());
        options.obs = if asked.practice {
            ObsChoice::StandIn
        } else {
            ObsChoice::ThisPc {
                port: asked.obs_port,
                password: None,
                settings_file: asked.obs_settings,
            }
        };
        let new_here = !options.folder.join(deck_core::store::DECK_FILE).exists();
        let engine = runtime
            .block_on(Engine::start(options))
            .map_err(|error| format!("The app couldn't start: {error}"))?;
        // Bigger words in Windows' own settings: here too, from the first screen
        let size = deck_core::deck::text_size_like(deck_system::effects::windows_text_size());
        if new_here && size > 100 {
            engine.change_settings(|settings| settings.text_size = size);
        }
        Ok(engine)
    });
    let engine = match started {
        Ok(engine) => engine,
        Err(problem) => {
            window.set_problem(problem.into());
            return window.run();
        }
    };
    ui::connect(&window, &engine);
    ui::listen_to_window(&window, &engine);
    if let Some(listener) = running {
        let shown = window.as_weak();
        deck_app::one_copy::answer(listener, move || {
            let _ = shown.upgrade_in_event_loop(|window| bring_forward(&window));
        });
    }
    restore_place(&window, engine.folder());
    if let Some(before) =
        deck_app::place::updated_from(engine.folder(), deck_core::VERSION, had_deck)
    {
        window.set_updated(before.into());
    }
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
    // Keys of the deck in use that run from a shortcut in any app (plan 9.15)
    #[cfg(windows)]
    deck_app::shortcuts::follow_keys(
        &engine,
        std::sync::Arc::new(deck_app::shortcuts::WindowsShortcuts),
    );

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
                // A phone or OBS just came: full speed before anything else
                rest_or_wake(&view, on_screen(&window));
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
                rest_or_wake(&ticking.borrow(), on_screen(&window));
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
                        wake();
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
                use deck_app::tray_alerts::{new_clip, new_message, news, Seen};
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
                        let message = new_message(&seen.borrow(), &view);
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
                        if let Some(words) = message {
                            tray.alert(deck_core::APP_NAME, &words);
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
    keep_place(&window, engine.folder());
    // A change made in the last moment before Quit, or one waiting for the stream to end,
    // is written now: nothing made in Edit deck is lost by quitting
    ui::save_before_quit(&window);
    engine.stop(); // OBS and the stream carry on
    runtime.shutdown_timeout(std::time::Duration::from_secs(1));
    result
}

/// The window opens where it was (plan 6.85): size and maximised before it shows, the place
/// once Windows can say which screens there are, and only when one of them still holds it.
/// A first start, or a kept window bigger than the screen, is fitted to it (plan 8.20).
fn restore_place(window: &ui::AppWindow, folder: &std::path::Path) {
    let kept = deck_app::place::load(folder);
    if let Some(place) = kept {
        window
            .window()
            .set_size(slint::PhysicalSize::new(place.width, place.height));
    }
    place_when_shown(window.as_weak(), kept, 0);
}

/// Fits and places the window once Windows has made it: the walk on a clean PC found that
/// right after the start there is no window yet to ask about screens, and started with
/// Windows it only shows from the tray. Asks again every 100 ms until it is there.
fn place_when_shown(
    weak: slint::Weak<ui::AppWindow>,
    kept: Option<deck_app::place::Place>,
    tries: u32,
) {
    slint::Timer::single_shot(std::time::Duration::from_millis(100), move || {
        use deck_app::place::Place;
        use slint::winit_030::WinitWindowAccessor;
        let Some(window) = weak.upgrade() else {
            return;
        };
        if window.window().with_winit_window(|_| ()).is_none() {
            // Up to a day in the tray: the timer is one call every 100 ms
            if tries < 864_000 {
                place_when_shown(weak, kept, tries + 1);
            }
            return;
        }
        type Screen = (i32, i32, u32, u32);
        let (screens, home): (Vec<Screen>, Option<Screen>) = window
            .window()
            .with_winit_window(|winit| {
                let of = |m: slint::winit_030::winit::monitor::MonitorHandle| {
                    (
                        m.position().x,
                        m.position().y,
                        m.size().width,
                        m.size().height,
                    )
                };
                let home = winit
                    .current_monitor()
                    .or_else(|| winit.primary_monitor())
                    .map(of);
                (winit.available_monitors().map(of).collect(), home)
            })
            .unwrap_or_default();
        let scale = window.window().scale_factor();
        let at_scale = |(w, h): (f32, f32)| ((w * scale) as u32, (h * scale) as u32);
        let least = at_scale((960.0, 600.0));
        let place = match kept {
            Some(place) if place.maximised => place,
            Some(place) => {
                let screen = screens
                    .iter()
                    .copied()
                    .find(|s| place.on_a_screen(std::slice::from_ref(s)))
                    .or(home);
                match screen {
                    Some(screen) if place.on_a_screen(&screens) => {
                        place.fitted(screen, scale, least)
                    }
                    // Off every screen: the middle of this one, at a size that fits
                    Some(screen) => Place::first(screen, scale, (place.width, place.height), least),
                    None => place,
                }
            }
            None => match home {
                Some(screen) => Place::first(screen, scale, at_scale((1280.0, 800.0)), least),
                None => return,
            },
        };
        if kept.map(|k| (k.width, k.height)) != Some((place.width, place.height)) {
            window
                .window()
                .set_size(slint::PhysicalSize::new(place.width, place.height));
        }
        if !kept.is_some_and(|k| k.maximised) || place.on_a_screen(&screens) {
            window
                .window()
                .set_position(slint::PhysicalPosition::new(place.x, place.y));
        }
        if place.maximised {
            window.window().set_maximized(true);
            window.set_maximized(true);
        }
    });
}

thread_local! {
    /// Efficiency mode while nothing waits on the app (`deck_app::rest`)
    static REST: RefCell<deck_app::rest::Rest> = RefCell::default();
}

/// Go to rest after a quiet while, or wake now: on every change and once a second.
fn rest_or_wake(view: &View, window_open: bool) {
    let may = deck_app::rest::may_rest(view, window_open);
    let change = REST.with(|rest| rest.borrow_mut().look(may, std::time::Instant::now()));
    if let Some(resting) = change {
        deck_system::rest::set(resting);
    }
}

/// Full speed now: the window is about to open.
fn wake() {
    let now = std::time::Instant::now();
    if REST
        .with(|rest| rest.borrow_mut().look(false, now))
        .is_some()
    {
        deck_system::rest::set(false);
    }
}

/// The window is on the screen: open, and not minimised.
fn on_screen(window: &ui::AppWindow) -> bool {
    window.window().is_visible() && !window.window().is_minimized()
}

/// Show the window in front, from the tray or from behind other windows
fn bring_forward(window: &ui::AppWindow) {
    use slint::winit_030::WinitWindowAccessor;
    wake();
    let _ = window.show();
    window.window().with_winit_window(|winit| {
        winit.set_minimized(false);
        winit.focus_window();
    });
}

/// Keeps where the window is, when it hides or the app ends
fn keep_place(window: &ui::AppWindow, folder: &std::path::Path) {
    let shown = window.window();
    let size = shown.size();
    let at = shown.position();
    if size.width == 0 || size.height == 0 {
        return;
    }
    deck_app::place::save(
        folder,
        &deck_app::place::Place {
            x: at.x,
            y: at.y,
            width: size.width,
            height: size.height,
            maximised: shown.is_maximized(),
        },
    );
}
