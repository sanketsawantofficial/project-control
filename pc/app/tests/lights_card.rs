//! Home's Lights card in the window, used as a person would (final design, "Home in
//! Evening mode"): nothing set up says how to set it up; set up, each light shows on or off
//! only as it says, and a press switches it and the card follows.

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
fn the_lights_card_switches_the_lights() {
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
    let light = runtime.block_on(deck_apps::fake::FakeElgato::start(false, 50));
    let bridge = runtime.block_on(deck_apps::fake::FakeHue::start());
    let folder = std::env::temp_dir().join(format!("deck-lights-card-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("pc")).unwrap();
    let mut home = deck_core::modes::plain_home();
    home.insert(
        0,
        deck_core::modes::Widget {
            kind: "lights".into(),
            size: "l".into(),
        },
    );
    let settings = Settings {
        profiles: vec![Profile::new(
            "Main",
            vec![Page::new(
                "Main",
                vec![Key::new("Clip", Action::new("replay.save", &[]))],
            )],
        )],
        welcomed: true,
        seen_tips: deck_app::tips::TIPS
            .iter()
            .map(|tip| tip.0.to_string())
            .collect(),
        home,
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
        .set_size(slint::LogicalSize::new(1366.0, 1600.0));
    settle(&window, &engine);

    // Nothing set up: the card says how, and Set up lights opens Settings › Other apps
    assert!(!shown(&window, "Lights").is_empty());
    press(&window, "Set up lights");
    settle(&window, &engine);
    assert_eq!(window.get_page(), "settings");
    assert_eq!(window.get_settings_category(), 7);
    window.set_page("home".into());

    // An Elgato light and a paired Hue Bridge set up: each shows as it says it is
    engine.change_settings(|settings| {
        settings
            .connections
            .insert("elgato".into(), format!("127.0.0.1:{}", light.at.port));
        settings
            .connections
            .insert("hue".into(), format!("127.0.0.1:{}", bridge.at.port));
        settings
            .connections
            .insert("hue.token".into(), deck_apps::fake::FakeHue::USER.into());
    });
    let words = |window: &ui::AppWindow| -> Vec<(String, String)> {
        window
            .get_home_widgets()
            .lights
            .iter()
            .map(|row| (row.name.to_string(), row.words.to_string()))
            .collect()
    };
    for _ in 0..20 {
        settle(&window, &engine);
        if words(&window).len() == 3 {
            break;
        }
    }
    assert_eq!(
        words(&window),
        [
            ("Elgato light".to_string(), "Off".to_string()),
            ("Desk".to_string(), "On, 39%".to_string()),
            ("Living room".to_string(), "Off".to_string()),
        ]
    );
    assert!(shown(&window, "Set up lights").is_empty());

    // A press switches the light and the card follows what the light says
    press_described(&window, "Turn off", "Turn off Desk");
    press_described(&window, "Turn on", "Turn on Elgato light");
    for _ in 0..20 {
        settle(&window, &engine);
        if words(&window)[1].1 == "Off" && words(&window)[0].1 != "Off" {
            break;
        }
    }
    assert!(
        !bridge.rooms.lock().unwrap()[0].1,
        "Desk is off at the bridge"
    );
    assert!(light.state.lock().unwrap().0, "the Elgato light is on");
    assert_eq!(words(&window)[0].1, "On, 50%");
    assert_eq!(words(&window)[1].1, "Off");
    press_described(&window, "Brighter", "Make Elgato light brighter");
    for _ in 0..20 {
        settle(&window, &engine);
        if words(&window)[0].1 == "On, 60%" {
            break;
        }
    }
    assert_eq!(words(&window)[0].1, "On, 60%");

    // A light that stops answering says so and offers no switch
    engine.change_settings(|settings| {
        settings
            .connections
            .insert("elgato".into(), "127.0.0.1:1".into());
    });
    for _ in 0..20 {
        settle(&window, &engine);
        if words(&window)[0].1.starts_with("Didn't answer") {
            break;
        }
    }
    assert!(words(&window)[0].1.starts_with("Didn't answer"));
    assert!(!shown(&window, "We can't switch it until it answers.").is_empty());

    let _ = std::fs::remove_dir_all(&folder);
}
