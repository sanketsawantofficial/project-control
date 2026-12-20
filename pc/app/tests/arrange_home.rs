//! Arrange Home in the window, used as a person would (final design, "Arrange Home" and
//! "Home in Evening mode"): widgets removed, sized, moved and added, each mode's own Home,
//! Reset for one mode only, and Evening's Home when Evening comes on.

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

fn kinds(window: &ui::AppWindow) -> Vec<String> {
    window
        .get_home_cells()
        .iter()
        .map(|cell| cell.kind.to_string())
        .collect()
}

#[test]
fn home_is_arranged_per_mode() {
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
    let folder = std::env::temp_dir().join(format!("deck-arrange-home-{}", std::process::id()));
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

    // Home with no mode, off air: the live timer, the figures and Panic wait for the stream
    assert_eq!(kinds(&window), ["check", "mic", "happened", "phones"]);
    assert_eq!(
        window.get_home_rows().row_count(),
        2,
        "two rows of two: check and mic, What happened and phones"
    );

    // Arrange: every widget shows, each with its bar; Panic has no Remove
    press(&window, "Arrange");
    settle(&window, &engine);
    assert!(window.get_home_arranging());
    assert_eq!(kinds(&window)[..3], ["live", "panic", "health"]);
    assert!(!shown(&window, "Arrange Home").is_empty());
    assert!(
        ElementHandle::find_by_accessible_label(&window, "Remove")
            .all(|e| e.accessible_description().as_deref() != Some("Remove Panic from Home")),
        "Panic can't be removed"
    );
    press_described(&window, "Remove", "Remove Mic level from Home");
    settle(&window, &engine);
    let home = engine.snapshot().settings.home.clone();
    assert!(!home.iter().any(|widget| widget.kind == "mic"));
    press_described(&window, "L", "Large: the whole row, Before you go live");
    settle(&window, &engine);
    assert_eq!(engine.snapshot().settings.home[3].size, "l");
    press_described(&window, "Earlier", "Move Panic earlier");
    settle(&window, &engine);
    assert_eq!(engine.snapshot().settings.home[0].kind, "panic");
    press_described(&window, "Notes", "Add Notes to Home");
    settle(&window, &engine);
    assert_eq!(
        engine
            .snapshot()
            .settings
            .home
            .last()
            .map(|w| w.kind.clone()),
        Some("notes".into())
    );
    assert!(
        !window
            .get_home_gallery()
            .iter()
            .any(|item| item.kind == "notes"),
        "Notes left the gallery"
    );

    // Evening's own Home: changed, then Reset for Evening only
    press_described(&window, "Evening", "Arrange Home for Evening");
    settle(&window, &engine);
    assert_eq!(window.get_home_arrange_mode(), "evening");
    assert_eq!(kinds(&window), ["song", "phones", "keys", "panic", "week"]);
    press_described(&window, "Remove", "Remove This week from Home");
    settle(&window, &engine);
    assert_eq!(engine.snapshot().settings.modes[3].home.len(), 4);
    press_described(
        &window,
        "Reset",
        "Put back the starting Home for Evening mode",
    );
    settle(&window, &engine);
    assert_eq!(
        engine.snapshot().settings.modes[3].home,
        deck_core::modes::starting_home("evening")
    );
    assert!(
        engine.snapshot().settings.home[0].kind == "panic",
        "no mode's Home kept its changes"
    );
    press(&window, "Done");
    settle(&window, &engine);
    assert!(!window.get_home_arranging());

    // Evening comes on: Home is Evening's, with the mini deck's keys, the song and the week
    window.invoke_pick_mode("evening".into());
    settle(&window, &engine);
    assert_eq!(kinds(&window), ["song", "phones", "keys", "week"]);
    let widgets = window.get_home_widgets();
    assert_eq!(widgets.song, "Nothing playing");
    assert_eq!(widgets.week, "No streams yet this week");
    assert_eq!(widgets.keys.row_count(), 1);
    assert!(!shown(&window, "Quick keys").is_empty());
    assert!(
        !shown(&window, "Clip").is_empty(),
        "the Everyday deck's key on Home"
    );
    window.invoke_home_notes("Call Sam back".into());
    settle(&window, &engine);
    assert_eq!(engine.snapshot().settings.notes, "Call Sam back");

    // A narrow window: one widget under another, the same widgets
    window
        .window()
        .set_size(slint::LogicalSize::new(720.0, 2400.0));
    settle(&window, &engine);
    assert!(!shown(&window, "Quick keys").is_empty());

    let _ = std::fs::remove_dir_all(&folder);
}
