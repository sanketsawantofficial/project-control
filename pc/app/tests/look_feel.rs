//! Settings › Look and feel in the window (final design): key shape and spacing change the
//! keys at once, From my channel art asks for a picture first, and Open Modes goes to each
//! mode's accent.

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
fn look_and_feel_changes_the_keys_at_once() {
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
    let folder = std::env::temp_dir().join(format!("deck-look-feel-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("pc")).unwrap();
    let deck = |name: &str| {
        Profile::new(
            name,
            vec![Page::new(
                "Main",
                vec![Key::new("Clip", Action::new("replay.save", &[]))],
            )],
        )
    };
    let settings = Settings {
        profiles: vec![deck("Streaming"), deck("Meetings"), deck("Everyday")],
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
        .set_size(slint::LogicalSize::new(1366.0, 2400.0));
    settle(&window, &engine);

    press(&window, "Settings");
    settle(&window, &engine);
    press(&window, "Look and feel");
    settle(&window, &engine);
    assert_eq!(window.get_settings_category(), 1);
    for words in [
        "Key shape",
        "Spacing",
        "Preview",
        "From my channel art",
        "Motion",
    ] {
        assert!(!shown(&window, words).is_empty(), "{words} is on the page");
    }
    assert!(
        !shown(&window, "Panic stays red").is_empty(),
        "the preview shows Panic"
    );

    // Square keys, compact: saved, and the window's keys change at once
    let theme = window.global::<ui::Theme>();
    assert_eq!(theme.get_key_round(), 1.0);
    window.invoke_set_key_shape("Square".into());
    settle(&window, &engine);
    window.invoke_set_key_spacing("Compact".into());
    settle(&window, &engine);
    let settings = engine.snapshot().settings;
    assert_eq!(settings.key_shape, "square");
    assert_eq!(settings.key_spacing, "compact");
    assert!(theme.get_key_round() < 0.5);
    assert!(theme.get_key_space() < 1.0);
    assert_eq!(window.get_settings().key_shape, "Square");

    // From my channel art with no picture in Profile: it says what to do, nothing changes
    press(&window, "Use its colour");
    settle(&window, &engine);
    let view = engine.snapshot();
    assert_eq!(view.settings.accent, settings.accent, "the accent stayed");
    assert!(
        view.toast
            .as_ref()
            .is_some_and(|toast| toast.text.contains("channel art as your picture")),
        "{:?}",
        view.toast.as_ref().map(|toast| toast.text.clone())
    );

    // An accent for each mode lives in Modes
    press(&window, "Open Modes");
    settle(&window, &engine);
    assert_eq!(window.get_settings_category(), 4);

    let _ = std::fs::remove_dir_all(&folder);
}
