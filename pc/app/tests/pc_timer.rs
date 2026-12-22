//! A timer key on the PC's deck, used as a person would (final design, "Phone: bar keys
//! for levels and a timer"): a click lists 5 to 120 minutes, then Start; Cancel starts
//! nothing; a running timer's click stops it, as before.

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
fn a_timer_key_on_the_pcs_deck_lists_its_lengths_first() {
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
    let folder = std::env::temp_dir().join(format!("deck-pc-timer-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("pc")).unwrap();
    let settings = Settings {
        profiles: vec![Profile::new(
            "Main",
            vec![Page::new(
                "Main",
                vec![
                    Key::new("Break", Action::new("countdown", &[("minutes", "12")])),
                    Key::new("Clip", Action::new("replay.save", &[])),
                ],
            )],
        )],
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
    let options = Options {
        folder: folder.join("pc"),
        obs: ObsChoice::At {
            url: fake.url(),
            password: None,
        },
        port: Some(0),
        laptop: Arc::new(FakeLaptop::new()),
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
        .set_size(slint::LogicalSize::new(1366.0, 1000.0));
    settle(&window, &engine);
    press(&window, "Deck");
    settle(&window, &engine);
    let id = engine.snapshot().settings.profiles[0].pages[0].keys[0]
        .id
        .clone();
    let tone = |engine: &Engine| {
        engine.snapshot().state["keyWords"][id.as_str()]["tone"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };

    // A click lists the lengths, opening on the nearest to its own 12 minutes
    window.invoke_key_clicked(0);
    settle(&window, &engine);
    assert_eq!(window.get_deck_timer_for(), id.as_str());
    assert_eq!(window.get_deck_timer_picked(), 10);
    assert!(!shown(&window, "Break: how long?").is_empty());
    press(&window, "Cancel");
    settle(&window, &engine);
    assert_eq!(window.get_deck_timer_for(), "");
    assert_ne!(tone(&engine), "on", "Cancel starts nothing");

    // 30 min, then Start
    window.invoke_key_clicked(0);
    settle(&window, &engine);
    press(&window, "30 min");
    press(&window, "Start");
    for _ in 0..10 {
        settle(&window, &engine);
        if tone(&engine) == "on" {
            break;
        }
    }
    assert_eq!(tone(&engine), "on");
    let text = engine.snapshot().state["keyWords"][id.as_str()]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(text.starts_with("30:") || text.starts_with("29:"), "{text}");
    assert_eq!(window.get_deck_timer_for(), "");

    // Running: a click stops it, with no list
    window.invoke_key_clicked(0);
    for _ in 0..10 {
        settle(&window, &engine);
        if tone(&engine) != "on" {
            break;
        }
    }
    assert_eq!(
        window.get_deck_timer_for(),
        "",
        "no list for a running timer"
    );
    assert_ne!(tone(&engine), "on", "the click stopped it");

    let _ = std::fs::remove_dir_all(&folder);
}
