//! The Stats page in the window, used as a person would: the tab it opens on, each tab
//! picked by hand, and what each shows.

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
use slint::{ComponentHandle, Model, PlatformError};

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

/// A tab of the page's tabs, not a side menu item of the same name.
fn press_tab(window: &ui::AppWindow, label: &str) {
    shown(window, label)
        .into_iter()
        // The side menu's items are tabs too: the page's tabs are right of it
        .find(|e| {
            e.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::Tab)
                && e.absolute_position().x > 300.0
        })
        .unwrap_or_else(|| panic!("no tab says \"{label}\""))
        .invoke_accessible_default_action();
}

#[test]
fn stats_opens_on_what_you_are_doing_and_each_tab_shows_its_figures() {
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
    let folder = std::env::temp_dir().join(format!("deck-stats-page-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("pc")).unwrap();
    let settings = Settings {
        profiles: vec![Profile::new(
            "Streaming",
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
        ..Settings::default()
    };
    deck_core::store::save(
        &folder.join("pc").join(deck_core::store::DECK_FILE),
        &settings,
    )
    .unwrap();
    // DaVinci Resolve is open, and Windows has the mic muted
    let laptop = Arc::new(FakeLaptop::new());
    laptop.set_open_apps(&["resolve.exe", "ms-teams.exe"]);
    laptop.set_mic(Some(true));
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
        .set_size(slint::LogicalSize::new(1366.0, 900.0));
    settle(&window, &engine);

    // Off air with an editor open: Stats opens on Editing
    press(&window, "Stats");
    settle(&window, &engine);
    assert_eq!(window.get_page(), "stats");
    assert_eq!(
        window.get_stats().tab,
        1,
        "Stats didn't open on Editing with Resolve open"
    );
    assert!(!shown(&window, "DaVinci Resolve is open").is_empty());
    // An editor's own figures (its playback) are never shared, so never guessed and never shown
    let stats = window.get_stats();
    let names: Vec<String> = stats
        .pc_cards
        .iter()
        .chain(stats.side.iter())
        .map(|card| card.label.to_string())
        .collect();
    assert!(!names.is_empty(), "Editing shows no figures");
    assert!(
        !names.iter().any(|name| name.contains("Playback")),
        "the editor's own figures were guessed: {names:?}"
    );
    assert!(!shown(&window, "Copy a report").is_empty());

    // The lines run from edge to edge: worked out for the chart's own width, not a set one
    let chart = ElementHandle::find_by_accessible_label(
        &window,
        "Chart of the graphics card's and processor's use, from 0 to 100 percent",
    )
    .next();
    if let Some(chart) = chart {
        let room = window.get_stats().chart_room;
        assert!(
            (chart.size().width - room).abs() < 1.0,
            "the chart is {} wide, its line {room}",
            chart.size().width
        );
    }

    // Meetings, picked by hand: Windows' mic, and it stays on Meetings
    press_tab(&window, "Meetings");
    settle(&window, &engine);
    assert_eq!(window.get_stats().tab, 2);
    assert!(!shown(&window, "Teams is open").is_empty());
    assert!(
        !shown(&window, "Mic in Windows: Muted, No app hears you").is_empty(),
        "Meetings didn't show Windows' mic"
    );
    settle(&window, &engine);
    assert_eq!(
        window.get_stats().tab,
        2,
        "a tab picked by hand moved by itself"
    );

    // This PC, and Streaming
    press_tab(&window, "This PC");
    settle(&window, &engine);
    assert_eq!(window.get_stats().tab, 3);
    assert!(!shown(&window, "OBS on this PC").is_empty());
    press_tab(&window, "Streaming");
    settle(&window, &engine);
    assert_eq!(window.get_stats().tab, 0);
    assert!(!shown(&window, "Bitrate, last 30 minutes").is_empty());

    // Show on phones: off takes the Stats tool off every deck's phones, on brings it back
    assert!(window.get_stats().on_phones);
    press(&window, "Show Stats on phones");
    settle(&window, &engine);
    assert!(
        !window.get_stats().on_phones,
        "Show on phones didn't turn off"
    );
    assert!(engine
        .snapshot()
        .settings
        .profiles
        .iter()
        .all(|deck| deck.hide_tabs.iter().any(|tab| tab == "stats")));
    press(&window, "Show Stats on phones");
    settle(&window, &engine);
    assert!(window.get_stats().on_phones);

    // Away and back: it opens on what you're doing again
    press(&window, "Home");
    settle(&window, &engine);
    press(&window, "Stats");
    settle(&window, &engine);
    assert_eq!(window.get_stats().tab, 1);

    // Nothing open any more: Streaming
    laptop.set_open_apps(&[]);
    for _ in 0..4 {
        settle(&window, &engine);
    }
    assert_eq!(window.get_stats().tab, 0);
    let _ = std::fs::remove_dir_all(&folder);
}
