//! Modes in the window, used as a person would (final design, "Settings: modes"):
//! Settings › Modes' switch and editor, a mode turned on by hand, the status island's menu,
//! and a mode coming on by itself when Teams comes to the front.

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

fn press_described(window: &ui::AppWindow, label: &str, description: &str) {
    ElementHandle::find_by_accessible_label(window, label)
        .find(|e| {
            e.accessible_description().as_deref() == Some(description) && e.size().width > 0.0
        })
        .unwrap_or_else(|| panic!("no \"{label}\" button for \"{description}\""))
        .invoke_accessible_default_action();
}

#[test]
fn modes_switch_by_hand_and_by_themselves() {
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
    let folder = std::env::temp_dir().join(format!("deck-modes-page-{}", std::process::id()));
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

    // Settings › Modes: the four starting modes, not switching by themselves
    press(&window, "Settings");
    settle(&window, &engine);
    press(&window, "Modes");
    settle(&window, &engine);
    assert_eq!(window.get_settings_category(), 3);
    assert_eq!(window.get_settings().modes.row_count(), 4);
    assert!(
        !window.get_modes_shown(),
        "the island has no menu while modes are off"
    );

    // Evening turned on by hand: the island says so, and the phones go to its deck
    press_described(
        &window,
        "Turn on",
        "Turn on Evening now, until the next thing that starts a mode",
    );
    settle(&window, &engine);
    let view = engine.snapshot();
    assert_eq!(view.mode.as_deref(), Some("evening"));
    assert_eq!(
        view.settings.profile().name,
        "Everyday",
        "Evening's deck came up"
    );
    assert_eq!(window.get_side().chip, "Evening mode");
    assert!(window.get_modes_shown());
    assert_eq!(window.get_mode_on(), "evening");

    // Edit Meetings: quiet alerts off, its accent, a program that starts it
    press_described(&window, "Edit", "Edit Meetings");
    settle(&window, &engine);
    shown(&window, "Quiet alerts in Meetings")
        .into_iter()
        .find(|e| e.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::Switch))
        .expect("Meetings' quiet alerts switch")
        .invoke_accessible_default_action();
    settle(&window, &engine);
    assert!(!engine.snapshot().settings.modes[1].quiet);
    window.invoke_mode_set("meetings".into(), "apps".into(), "zoom, slack.exe".into());
    settle(&window, &engine);
    assert_eq!(
        engine.snapshot().settings.modes[1].starts,
        deck_core::modes::Starts::Apps(vec!["zoom.exe".into(), "slack.exe".into()])
    );
    window.invoke_mode_set("meetings".into(), "accent".into(), "Teal".into());
    settle(&window, &engine);
    assert_eq!(engine.snapshot().settings.modes[1].accent, "teal");
    assert!(
        !shown(&window, "Earlier").is_empty(),
        "the editor offers Earlier and Later"
    );

    // Switch by themselves: Zoom in front brings Meetings on, with its deck
    shown(&window, "Switch by themselves")
        .into_iter()
        .find(|e| e.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::Switch))
        .expect("the Switch by themselves switch")
        .invoke_accessible_default_action();
    settle(&window, &engine);
    assert!(engine.snapshot().settings.modes_auto);
    laptop.set_front("zoom.exe");
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    while engine.snapshot().mode.as_deref() != Some("meetings") {
        assert!(
            std::time::Instant::now() < deadline,
            "Meetings didn't come on with Zoom in front: {:?}",
            engine.snapshot().mode
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    settle(&window, &engine);
    let view = engine.snapshot();
    assert_eq!(view.mode_why, "Zoom came to the front");
    assert_eq!(view.settings.profile().name, "Meetings");
    assert_eq!(window.get_side().chip, "Meetings mode");

    // The island's menu: No mode, picked by hand, holds while Zoom stays in front
    window.invoke_pick_mode("".into());
    settle(&window, &engine);
    std::thread::sleep(Duration::from_millis(1500));
    settle(&window, &engine);
    assert_eq!(engine.snapshot().mode, None, "a hand pick didn't hold");
    assert_ne!(window.get_side().chip, "Meetings mode");

    // A new mode, then removed
    press(&window, "New mode");
    settle(&window, &engine);
    assert_eq!(engine.snapshot().settings.modes.len(), 5);
    assert_eq!(window.get_mode_editing(), "mode-1");
    press_described(&window, "Remove", "Remove New mode");
    settle(&window, &engine);
    assert_eq!(engine.snapshot().settings.modes.len(), 4);

    let _ = std::fs::remove_dir_all(&folder);
}
