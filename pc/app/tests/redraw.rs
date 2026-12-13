//! A redraw keeps the lists on screen (owner, 13 Dec): the key being dragged stayed stuck
//! half-way, and a sound's new name jumped back while typing, because each redraw made a
//! new list and so new keys and new name boxes. One test: the platform is set once per run.

use std::sync::Arc;
use std::time::Duration;

use deck_app::{ui, Engine, ObsChoice, Options};
use deck_core::deck::{Action, Key, Page, Profile, Settings};
use deck_core::laptop::FakeLaptop;
use deck_link::Timing;
use deck_obs::FakeObs;
use slint::ComponentHandle;

#[test]
fn a_redraw_keeps_the_keys_and_sounds_on_screen() {
    i_slint_backend_testing::init_no_event_loop();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let fake = runtime.block_on(FakeObs::start()).unwrap();
    let folder = std::env::temp_dir().join(format!("deck-redraw-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("pc")).unwrap();
    let keys = ["Gameplay", "BRB", "Ending"]
        .iter()
        .map(|name| Key::new(name, Action::new("scene", &[("name", name)])))
        .collect();
    let settings = Settings {
        profiles: vec![Profile::new("Streaming", vec![Page::new("Main", keys)])],
        welcomed: true,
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
    ui::show(&window, &engine.snapshot());
    let keys = window.get_deck().keys;
    let sounds = window.get_sounds().rows;
    assert_eq!(slint::Model::row_count(&keys), 3);

    // A new revision, as when OBS's state or a phone's battery changes
    let mut view = engine.snapshot();
    view.revision += 1_000;
    ui::show(&window, &view);
    assert!(
        window.get_deck().keys == keys,
        "a redraw made a new list of keys"
    );
    assert!(
        window.get_sounds().rows == sounds,
        "a redraw made a new list of sounds"
    );
    let _ = std::fs::remove_dir_all(&folder);
}
