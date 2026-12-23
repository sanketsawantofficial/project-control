//! The first run, used as a person would (final design, "Onboarding 1" to "6"): the
//! welcome, what it's for, the apps found on this PC, the phone (later), your look and
//! your decks, ready with a key to try.

//! One test: the window's platform can be set once per run.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use deck_app::{ui, Engine, ObsChoice, Options};
use deck_core::deck::Settings;
use deck_core::laptop::FakeLaptop;
use deck_link::Timing;
use deck_obs::FakeObs;
use i_slint_backend_testing::ElementHandle;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, PlatformError};

struct Headless {
    window: Rc<MinimalSoftwareWindow>,
    clock: Rc<Cell<Duration>>,
}

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.window.clone())
    }
    fn duration_since_start(&self) -> Duration {
        self.clock.get()
    }
}

thread_local! {
    static CLOCK: std::cell::RefCell<Option<Rc<Cell<Duration>>>> = const { std::cell::RefCell::new(None) };
}

/// Move the test's clock on and draw a frame, as the screen would.
fn tick(window: &ui::AppWindow, by: Duration) {
    CLOCK.with(|clock| {
        let clock = clock.borrow();
        let clock = clock.as_ref().unwrap();
        clock.set(clock.get() + by);
    });
    slint::platform::update_timers_and_animations();
    let _ = window.window().take_snapshot();
}

fn settle(window: &ui::AppWindow, engine: &Engine) {
    for _ in 0..4 {
        std::thread::sleep(Duration::from_millis(60));
        ui::show(window, &engine.snapshot());
        tick(window, Duration::from_millis(400));
    }
}

fn shown(window: &ui::AppWindow, label: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, label)
        .filter(|e| e.size().width > 0.0 && e.computed_opacity() > 0.0)
        .collect()
}

fn press(window: &ui::AppWindow, label: &str) {
    shown(window, label)
        .first()
        .unwrap_or_else(|| panic!("nothing on screen says \"{label}\""))
        .invoke_accessible_default_action();
}

/// A card to pick, by its tick box: a deck behind setup can have the same name by now.
fn pick(window: &ui::AppWindow, label: &str) {
    shown(window, label)
        .into_iter()
        .find(|element| element.accessible_checked().is_some())
        .unwrap_or_else(|| panic!("no card to pick says \"{label}\""))
        .invoke_accessible_default_action();
}

#[test]
fn the_first_run_goes_through_its_six_steps() {
    let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let clock = Rc::new(Cell::new(Duration::ZERO));
    slint::platform::set_platform(Box::new(Headless {
        window: adapter.clone(),
        clock: clock.clone(),
    }))
    .unwrap();
    CLOCK.with(|c| *c.borrow_mut() = Some(clock));
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let fake = runtime.block_on(FakeObs::start()).unwrap();
    let folder = std::env::temp_dir().join(format!("deck-first-run-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("pc")).unwrap();
    // A new PC: nothing set up yet
    deck_core::store::save(
        &folder.join("pc").join(deck_core::store::DECK_FILE),
        &Settings::default(),
    )
    .unwrap();
    let laptop = Arc::new(FakeLaptop::new());
    laptop.set_installed_apps(&[
        ("Discord", "Discord.lnk"),
        ("Notepad", "Notepad.lnk"),
        ("Steamworks Tools", "Steamworks.lnk"),
    ]);
    let options = Options {
        folder: folder.join("pc"),
        obs: ObsChoice::At {
            url: fake.url(),
            password: None,
        },
        port: Some(0),
        laptop: laptop.clone(),
        pc_name: "Streaming PC".into(),
        timing: Timing::default(),
        retry: Duration::from_millis(50),
        stats_every: Duration::from_millis(100),
        announce: false,
    };
    let engine = runtime.block_on(Engine::start(options)).unwrap();
    let _inside = runtime.enter();
    let window = ui::window().unwrap();
    ui::connect(&window, &engine);
    window.show().unwrap();
    window
        .window()
        .set_size(slint::LogicalSize::new(1366.0, 1600.0));
    settle(&window, &engine);
    settle(&window, &engine);

    // 1. The welcome: no account, Panic and Mic Guard, change everything
    assert!(window.get_first_run());
    assert!(!shown(
        &window,
        "No account. It works over your own Wi-Fi, between your phone and this PC."
    )
    .is_empty());
    press(&window, "Get started");
    settle(&window, &engine);
    // 2. What it's for: Gaming
    press(&window, "Gaming");
    settle(&window, &engine);
    assert!(engine
        .snapshot()
        .settings
        .uses
        .iter()
        .any(|u| u == "gaming"));
    press(&window, "Next: your apps");
    settle(&window, &engine);
    // 3. Your apps: Discord is found and goes with Gaming; Steamworks isn't Steam
    let apps = window.get_apps_found();
    let names: Vec<String> = (0..slint::Model::row_count(&apps))
        .filter_map(|i| slint::Model::row_data(&apps, i))
        .map(|app| app.name.to_string())
        .collect();
    assert_eq!(names, ["Discord"]);
    assert!(slint::Model::row_data(&apps, 0).unwrap().use_on);
    assert!(!shown(&window, "Use Discord").is_empty());
    press(&window, "Next: your phone");
    settle(&window, &engine);
    // The decks for your picks are there before the phone is, so it opens on keys
    let decks = || -> Vec<(String, bool)> {
        (engine.snapshot().settings.profiles.iter())
            .map(|deck| {
                let keys = deck.pages.iter().any(|page| !page.keys.is_empty());
                (deck.name.clone(), keys)
            })
            .collect()
    };
    assert_eq!(decks(), [("Gaming".to_string(), true)]);
    // Back, other picks: their decks, and none left over from the old pick
    press(&window, "Back");
    settle(&window, &engine);
    press(&window, "Back");
    settle(&window, &engine);
    for name in ["Gaming", "Work", "Everyday"] {
        pick(&window, name);
        settle(&window, &engine);
    }
    assert_eq!(engine.snapshot().settings.uses, ["work", "everyday"]);
    press(&window, "Next: your apps");
    settle(&window, &engine);
    press(&window, "Next: your phone");
    settle(&window, &engine);
    let names: Vec<String> = decks().into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["Meetings", "Work", "Everyday"]);
    assert_eq!(engine.snapshot().settings.profile().name, "Meetings");
    // 4. Your phone: later
    press(&window, "Pair later: your look");
    settle(&window, &engine);
    // 5. Your look: round keys
    press(&window, "Round");
    settle(&window, &engine);
    assert_eq!(engine.snapshot().settings.key_shape, "round");
    press(&window, "Next: your decks");
    settle(&window, &engine);
    // 6. Your decks: the ones for your picks to choose from, the rest behind See all
    assert!(!shown(
        &window,
        "Meetings: Mute, camera, hand and leave in Zoom, Teams and Meet, and your desk, picked"
    )
    .is_empty());
    assert!(shown(
        &window,
        "Streaming: Your scenes, mic, clip, record, going live and a Mix page of bars"
    )
    .is_empty());
    let settings = engine.snapshot().settings.clone();
    assert!(
        settings
            .profile()
            .pages
            .iter()
            .any(|page| !page.keys.is_empty()),
        "a deck to try"
    );
    press(&window, "Open my deck");
    settle(&window, &engine);
    assert!(engine.snapshot().settings.welcomed);
    assert_eq!(window.get_page(), "deck");
    engine.stop();
    let _ = std::fs::remove_dir_all(&folder);
}
