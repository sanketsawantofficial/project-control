//! Bar keys on the PC's deck (final design): a slider key draws its sound's level as a
//! fill, and a drag or the wheel sets the level, which OBS then reports back.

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
fn a_bar_key_sets_its_sounds_level() {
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
    let folder = std::env::temp_dir().join(format!("deck-bar-keys-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("pc")).unwrap();
    let deck = |name: &str| {
        Profile::new(
            name,
            vec![Page::new(
                "Main",
                vec![
                    Key::new(
                        "Music",
                        Action::new("volume.slider", &[("source", "Desktop Audio")]),
                    ),
                    Key::new("Clip", Action::new("replay.save", &[])),
                ],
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

    press(&window, "Deck");
    settle(&window, &engine);
    let level = |engine: &Engine| {
        let view = engine.snapshot();
        let id = view.settings.profile().pages[0].keys[0].id.clone();
        view.state["keyWords"][&id]["level"].as_u64()
    };
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    while level(&engine).is_none() {
        assert!(
            std::time::Instant::now() < deadline,
            "OBS never reported Music's level"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    settle(&window, &engine);
    let tile = window.get_deck().keys.row_data(0).unwrap();
    assert!(tile.bar, "Music draws as a bar");
    assert!(tile.level >= 0);
    assert!(
        !window.get_deck().keys.row_data(1).unwrap().bar,
        "Clip is a plain key"
    );

    // A drag to 40: OBS sets Desktop Audio, and the bar shows what OBS reads back
    window.invoke_key_level(0, 40);
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    while level(&engine) != Some(40) {
        assert!(
            std::time::Instant::now() < deadline,
            "OBS didn't take 40: {:?}",
            level(&engine)
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    settle(&window, &engine);
    assert_eq!(window.get_deck().keys.row_data(0).unwrap().level, 40);
    let music = shown(&window, "Music, 40%");
    assert!(music.is_empty() || music[0].accessible_value().as_deref() == Some("40%"));

    let _ = std::fs::remove_dir_all(&folder);
}
