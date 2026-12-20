//! Settings › Tips and reminders, used as a person would (final design, "Settings: tips
//! and reminders"): Later on Home's newer version, the favourites suggestion stopped by
//! three Not nows and turned back on, page tips off, and Quiet mode holding them all.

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
fn tips_and_reminders_back_off_and_go_quiet() {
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
    let folder = std::env::temp_dir().join(format!("deck-tips-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("pc")).unwrap();
    let mut deck = Profile::new(
        "Streaming",
        vec![Page::new(
            "Main",
            vec![Key::new("Clip", Action::new("replay.save", &[]))],
        )],
    );
    deck.id = "d1".into();
    // No tips seen yet, so Home's tip shows
    let settings = Settings {
        profiles: vec![deck],
        welcomed: true,
        check_updates: true,
        ..Settings::default()
    };
    deck_core::store::save(
        &folder.join("pc").join(deck_core::store::DECK_FILE),
        &settings,
    )
    .unwrap();
    // The favourites suggestion, already turned down three times
    std::fs::write(
        folder.join("pc").join(deck_core::usage::FILE),
        r#"{"version":1,"decks":{},"skips":3,"restUntil":1}"#,
    )
    .unwrap();
    let laptop = Arc::new(FakeLaptop::new());
    laptop.set_web(Some(r#"{"version":"999.0.0"}"#));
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

    // Home: the newer version, put away with Later until the next one
    assert_eq!(window.get_home().update, "Version 999.0.0 is ready");
    assert!(window.get_page_tips().row_count() > 0, "Home's tip shows");
    press_described(
        &window,
        "Later",
        "Puts this version away; the next one shows again",
    );
    settle(&window, &engine);
    assert_eq!(engine.snapshot().settings.update_later, "999.0.0");
    assert_eq!(window.get_home().update, "");

    // Settings › Tips and reminders, in You after Look and feel
    press(&window, "Settings");
    settle(&window, &engine);
    press(&window, "Tips and reminders");
    settle(&window, &engine);
    assert_eq!(window.get_settings_category(), 2);
    assert!(window.get_settings().favourites_stopped);
    assert!(!shown(&window, "Problems with the stream").is_empty());

    // Three Not nows stopped the favourites suggestion: Turn back on
    press_described(
        &window,
        "Turn back on",
        "Put your favourites first? may show again",
    );
    settle(&window, &engine);
    assert_eq!(engine.snapshot().usage.skips, 0);
    assert!(!window.get_settings().favourites_stopped);
    assert!(shown(&window, "Turn back on").is_empty());

    // Quiet mode holds the tips; problems with the stream are not on this switch
    switch(&window, "Quiet mode");
    settle(&window, &engine);
    assert!(engine.snapshot().settings.quiet_mode);
    assert_eq!(
        window.get_page_tips().row_count(),
        0,
        "no tips in Quiet mode"
    );
    switch(&window, "Quiet mode");
    settle(&window, &engine);
    assert!(!engine.snapshot().settings.quiet_mode);
    assert!(window.get_page_tips().row_count() > 0);

    // Page tips off: none show, and Show tips again turns them back on
    switch(&window, "Page tips");
    settle(&window, &engine);
    assert!(engine.snapshot().settings.tips_off);
    assert_eq!(window.get_page_tips().row_count(), 0);
    press(&window, "Show tips again");
    settle(&window, &engine);
    assert!(!engine.snapshot().settings.tips_off);
    assert!(window.get_page_tips().row_count() > 0);

    let _ = std::fs::remove_dir_all(&folder);
}

fn switch(window: &ui::AppWindow, label: &str) {
    shown(window, label)
        .into_iter()
        .find(|e| e.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::Switch))
        .unwrap_or_else(|| panic!("no \"{label}\" switch"))
        .invoke_accessible_default_action();
}
