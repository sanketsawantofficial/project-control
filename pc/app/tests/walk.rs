//! Walk-through tests (plan 8.11): the real window, driven like a person would: find a
//! button by the words a screen reader hears and press it, then see that something
//! happened. A button that does nothing fails here. One test: the window's platform can
//! be set once per run.

use std::sync::Arc;
use std::time::Duration;

use deck_app::{ui, Engine, ObsChoice, Options};
use deck_core::laptop::FakeLaptop;
use deck_link::Timing;
use deck_obs::FakeObs;
use i_slint_backend_testing::{ElementHandle, ElementRoot};
use slint::ComponentHandle;

/// Press the first thing whose spoken words are `label`, as a person would.
fn press(window: &ui::AppWindow, label: &str) {
    // Let a new page appear and its fade-in finish first, as a person waits to see it
    let _ = ElementHandle::find_by_accessible_label(window, label).count();
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(500));
    let found: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(window, label)
        .filter(|element| element.size().width > 0.0 && element.computed_opacity() > 0.0)
        .collect();
    let first = found.first().unwrap_or_else(|| {
        let all: Vec<String> = window
            .root_element()
            .query_descendants()
            .find_all()
            .iter()
            .filter(|e| e.accessible_label().is_some_and(|l| l.contains(label)))
            .map(|e| {
                format!(
                    "{:?} {:?} {}",
                    e.type_name(),
                    e.size(),
                    e.computed_opacity()
                )
            })
            .collect();
        panic!("nothing on screen says \"{label}\"; near it: {all:?}")
    });
    first.invoke_accessible_default_action();
}

/// Let the window catch up with what the engine knows.
fn settle(window: &ui::AppWindow, engine: &Engine) {
    for _ in 0..3 {
        std::thread::sleep(Duration::from_millis(60));
        i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(300));
        ui::show(window, &engine.snapshot());
    }
}

#[test]
fn a_person_walks_through_the_window() {
    i_slint_backend_testing::init_no_event_loop();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let fake = runtime.block_on(FakeObs::start()).unwrap();
    let folder = std::env::temp_dir().join(format!("deck-walk-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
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
        .set_size(slint::LogicalSize::new(1280.0, 800.0));
    settle(&window, &engine);

    // The sidebar takes you to each page
    for (words, page) in [
        ("Sounds", "sounds"),
        ("Routines", "routines"),
        ("Settings", "settings"),
        ("About", "about"),
        ("Home", "home"),
    ] {
        press(&window, words);
        assert_eq!(window.get_page(), page, "pressing {words}");
    }

    // About › Guide opens the guide on the website
    press(&window, "About");
    press(&window, "Guide");
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        laptop
            .calls()
            .iter()
            .any(|(what, at)| what == "open_website" && at.ends_with("/guide.html")),
        "Guide opened nothing: {:?}",
        laptop.calls()
    );

    // An empty Routines page: one click adds a ready-made routine
    press(&window, "Routines");
    press(&window, deck_app::routine_editor::STARTERS[0]);
    std::thread::sleep(Duration::from_millis(200));
    let saved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join("pc").join("deck.json")).unwrap())
            .unwrap();
    assert_eq!(
        saved["routines"].as_array().map(Vec::len),
        Some(1),
        "the starter added no routine"
    );

    // Edit deck: a new page, started with the Streaming set, saved for the phones
    press(&window, "Deck");
    press(&window, "Edit deck");
    press(&window, "New page");
    press(&window, deck_app::editor::PAGE_STARTERS[0]);
    press(&window, "Save deck");
    std::thread::sleep(Duration::from_millis(200));
    let saved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join("pc").join("deck.json")).unwrap())
            .unwrap();
    let pages = saved["profiles"][0]["pages"].as_array().unwrap();
    let last = pages.last().unwrap();
    assert_eq!(
        last["keys"].as_array().map(Vec::len),
        Some(6),
        "the new page has the Streaming set: {last}"
    );

    engine.stop();
}
