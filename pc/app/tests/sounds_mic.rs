//! Sounds › Sound settings › Where sounds play, used as a person would (final design,
//! "Sounds into your mic"): Into my mic on a PC with no virtual cable, the free cable's
//! page, the cable found once it is in, and back to Only here.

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

fn press_described(window: &ui::AppWindow, label: &str, description: &str) {
    ElementHandle::find_by_accessible_label(window, label)
        .find(|e| {
            e.accessible_description().as_deref() == Some(description) && e.size().width > 0.0
        })
        .unwrap_or_else(|| panic!("no \"{label}\" button for \"{description}\""))
        .invoke_accessible_default_action();
}

#[test]
fn sounds_go_into_the_mic_through_a_virtual_cable() {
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
    let folder = std::env::temp_dir().join(format!("deck-sounds-mic-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("pc")).unwrap();
    let settings = Settings {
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
        .set_size(slint::LogicalSize::new(1366.0, 1600.0));
    settle(&window, &engine);

    // Sounds › Settings: Stream is picked at first
    press(&window, "Sounds");
    settle(&window, &engine);
    press_described(
        &window,
        "Settings",
        "Sound settings: play both, quieter music, where they play",
    );
    settle(&window, &engine);
    assert_eq!(window.get_sounds().place, "stream");
    assert!(!shown(&window, "Into my mic").is_empty());

    // Into my mic on a PC with no virtual cable: the app says so and offers the free one
    press(&window, "Into my mic");
    settle(&window, &engine);
    let view = engine.snapshot();
    assert!(view.settings.sounds_into_mic);
    assert!(!view.settings.sounds_on_laptop);
    assert_eq!(view.sound_cable, Some(None));
    assert_eq!(window.get_sounds().cable, "missing");
    assert!(window.get_sounds().r#where.contains("into your mic"));
    press(&window, "Set it up");
    settle(&window, &engine);
    assert!(laptop
        .calls()
        .contains(&("open_website".into(), "https://vb-audio.com/Cable/".into())));

    // The cable is in now: Check again finds it and shows the three steps
    fake.world()
        .sound_outputs
        .push("CABLE Input (VB-Audio Virtual Cable)".into());
    press(&window, "Check again");
    settle(&window, &engine);
    assert_eq!(
        window.get_sounds().cable,
        "CABLE Input (VB-Audio Virtual Cable)"
    );
    assert!(shown(&window, "Set it up").is_empty());

    // Only here: sounds stay on this PC, the cable steps go
    press(&window, "Only here");
    settle(&window, &engine);
    let view = engine.snapshot();
    assert!(view.settings.sounds_on_laptop);
    assert!(!view.settings.sounds_into_mic);
    assert_eq!(window.get_sounds().place, "here");

    let _ = std::fs::remove_dir_all(&folder);
}
