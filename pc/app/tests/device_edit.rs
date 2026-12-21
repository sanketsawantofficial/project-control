//! Edit keys for every device, used as a person would (final design): Edit for picks a
//! device and says how many keys show there, a key kept off the tablet is counted out, and
//! the watch takes the phone's first keys, with Undo putting back what it had.

//! One test: the window's platform can be set once per run.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use deck_app::{ui, Engine, ObsChoice, Options};
use deck_core::deck::{Action, Key, Page, Profile, Settings};
use deck_core::laptop::FakeLaptop;
use deck_link::Timing;
use deck_obs::FakeObs;
use i_slint_backend_testing::ElementHandle;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::Model;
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

#[test]
fn edit_deck_shows_each_device_and_the_watch_copies_the_phone() {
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
    let folder = std::env::temp_dir().join(format!("deck-devices-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("pc")).unwrap();
    let mut keys: Vec<Key> = (1..=8)
        .map(|n| {
            Key::new(
                &format!("Key {n}"),
                Action::new("media", &[("key", "play_pause")]),
            )
        })
        .collect();
    keys[7].set_shown_on("tablet", false);
    let mut other = Key::new("Far away", Action::new("media", &[("key", "next")]));
    other.on_watch = true;
    let deck = Profile::new(
        "Streaming",
        vec![Page::new("Main", keys), Page::new("More", vec![other])],
    );
    let settings = Settings {
        profiles: vec![deck],
        welcomed: true,
        seen_tips: deck_app::tips::TIPS
            .iter()
            .map(|tip| tip.0.to_string())
            .collect(),
        ..Settings::default()
    };
    deck_core::store::save(
        &folder.join("pc").join(deck_core::store::DECK_FILE),
        &settings,
    )
    .unwrap();
    let laptop = Arc::new(FakeLaptop::new());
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
        .set_size(slint::LogicalSize::new(1366.0, 1400.0));
    settle(&window, &engine);
    press(&window, "Deck");
    settle(&window, &engine);
    press(&window, "Edit deck");
    settle(&window, &engine);
    assert!(window.get_deck().editing);

    // Each device's count: one key is kept off the tablet; one key on page 2 is on the watch
    let counts: Vec<i32> = window.get_deck().device_counts.iter().collect();
    assert_eq!(counts[0], 8, "the phone shows all eight");
    assert_eq!(counts[1], 7, "one is kept off the tablet");
    assert_eq!(window.get_deck().watch_picked, 1);
    press(&window, "Tablet");
    settle(&window, &engine);
    assert!(!shown(
        &window,
        "7 of this page's 8 keys show on the Tablet. A key's menu has Show on."
    )
    .is_empty());
    press(&window, "Mini deck");
    settle(&window, &engine);
    assert!(!shown(
        &window,
        "The mini deck shows 6 keys of one page: 8 show here, so 2 don't fit."
    )
    .is_empty());

    // The watch takes the phone's first six keys, in place of the one it had
    press(&window, "Watch");
    settle(&window, &engine);
    press(&window, "Copy the phone's first keys");
    settle(&window, &engine);
    let profile = engine.snapshot().settings.profiles[0].clone();
    let on: Vec<&str> = profile
        .pages
        .iter()
        .flat_map(|page| &page.keys)
        .filter(|key| key.on_watch)
        .map(|key| key.label.as_str())
        .collect();
    assert_eq!(on, ["Key 1", "Key 2", "Key 3", "Key 4", "Key 5", "Key 6"]);
    assert_eq!(window.get_deck().watch_picked, 6);

    // Undo puts back what the watch had
    press(&window, "Undo");
    settle(&window, &engine);
    let profile = engine.snapshot().settings.profiles[0].clone();
    assert!(profile.pages[1].keys[0].on_watch);
    assert!(!profile.pages[0].keys[0].on_watch);

    let _ = std::fs::remove_dir_all(&folder);
}
