//! What Narrator hears (plan 8.29): on every page of the real window, everything a person
//! can press, tick, type in or slide says what it is. A control with no name is read as
//! "button" and nothing else, so a Narrator user can't tell what it does. One test: the
//! window's platform can be set once per run.

use std::sync::Arc;
use std::time::Duration;

use deck_app::{ui, Engine, ObsChoice, Options};
use deck_core::laptop::FakeLaptop;
use deck_link::Timing;
use deck_obs::FakeObs;
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementRoot};
use slint::ComponentHandle;

/// The roles a person acts on: each needs a name of its own.
const ACTED_ON: [AccessibleRole; 10] = [
    AccessibleRole::Button,
    AccessibleRole::Checkbox,
    AccessibleRole::Combobox,
    AccessibleRole::Slider,
    AccessibleRole::Spinbox,
    AccessibleRole::Tab,
    AccessibleRole::TextInput,
    AccessibleRole::Switch,
    AccessibleRole::ListItem,
    AccessibleRole::RadioButton,
];

fn shown(element: &ElementHandle) -> bool {
    let size = element.size();
    size.width > 0.0 && size.height > 0.0 && element.computed_opacity() > 0.0
}

/// Every control on screen now that Narrator would read without a name.
fn nameless(window: &ui::AppWindow, page: &str) -> Vec<String> {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(500));
    window
        .root_element()
        .query_descendants()
        .find_all()
        .into_iter()
        .filter(shown)
        .filter_map(|element| {
            let role = element.accessible_role()?;
            if !ACTED_ON.contains(&role) {
                return None;
            }
            let label = element.accessible_label().unwrap_or_default();
            if !label.trim().is_empty() {
                return None;
            }
            let at = element.absolute_position();
            Some(format!(
                "{page}: a {role:?} ({}) at {:.0},{:.0} has no name",
                element.type_name().unwrap_or_default(),
                at.x,
                at.y
            ))
        })
        .collect()
}

/// Press the first thing on screen whose spoken words are `label`.
fn press(window: &ui::AppWindow, label: &str) {
    // Let a new page appear and its fade-in finish first, as a person waits to see it
    let _ = ElementHandle::find_by_accessible_label(window, label).count();
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(500));
    ElementHandle::find_by_accessible_label(window, label)
        .find(shown)
        .unwrap_or_else(|| panic!("nothing on screen says \"{label}\""))
        .invoke_accessible_default_action();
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
fn narrator_can_name_every_control_on_every_page() {
    i_slint_backend_testing::init_no_event_loop();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let fake = runtime.block_on(FakeObs::start()).unwrap();
    let folder = std::env::temp_dir().join(format!("deck-narrator-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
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
    // A tall window, so every page's controls are laid out without scrolling
    window
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 2400.0));
    settle(&window, &engine);

    let mut missing = nameless(&window, "first start");
    // The first start is the whole page: the app behind it can't be read or reached yet
    assert!(
        !ElementHandle::find_by_accessible_label(&window, "Edit deck").any(|e| shown(&e))
            && !ElementHandle::find_by_accessible_label(&window, "Home").any(|e| shown(&e)),
        "Narrator reads the app behind the first start"
    );
    press(&window, "Skip setup");
    settle(&window, &engine);
    for page in ["Home", "Deck", "Sounds", "Routines", "Phones"] {
        press(&window, page);
        settle(&window, &engine);
        missing.extend(nameless(&window, page));
    }

    // Every category of Settings
    press(&window, "Settings");
    settle(&window, &engine);
    let categories: Vec<String> =
        ElementHandle::find_by_accessible_label(&window, "Settings categories")
            .find(shown)
            .expect("Settings shows its categories")
            .query_descendants()
            .match_accessible_role(AccessibleRole::Button)
            .find_all()
            .iter()
            .filter_map(|item| item.accessible_label().map(|l| l.to_string()))
            .filter(|label| !label.is_empty())
            .collect();
    assert!(
        categories.len() > 3,
        "Settings has its categories: {categories:?}"
    );
    for category in &categories {
        let list = ElementHandle::find_by_accessible_label(&window, "Settings categories")
            .find(shown)
            .unwrap();
        list.query_descendants()
            .match_accessible_label(category.as_str())
            .find_first()
            .unwrap()
            .invoke_accessible_default_action();
        settle(&window, &engine);
        missing.extend(nameless(&window, &format!("Settings › {category}")));
    }

    // Edit deck, a new page of keys and a key open in the side panel (Home first: Settings
    // has a category called Deck too)
    press(&window, "Home");
    press(&window, "Deck");
    press(&window, "Edit deck");
    settle(&window, &engine);
    missing.extend(nameless(&window, "Edit deck"));
    press(&window, "New page");
    settle(&window, &engine);
    missing.extend(nameless(&window, "Edit deck › New page"));
    press(&window, deck_app::editor::PAGE_STARTERS[0]);
    settle(&window, &engine);
    missing.extend(nameless(&window, "Edit deck › a page of keys"));
    press(&window, "Done");
    settle(&window, &engine);

    // A ready-made routine, open to change
    press(&window, "Routines");
    press(&window, deck_app::routine_editor::STARTERS[0]);
    settle(&window, &engine);
    missing.extend(nameless(&window, "Routines › a routine"));

    // Streaming's own pages and Stats; the show plan with parts in it, run from its page
    for page in ["Stats", "Chapters", "Giveaway", "Chat", "Show plan"] {
        press(&window, page);
        settle(&window, &engine);
        missing.extend(nameless(&window, page));
    }
    press(&window, "Gaming night");
    settle(&window, &engine);
    missing.extend(nameless(&window, "Show plan › a plan"));
    let part = |engine: &Engine| engine.snapshot().state["planRun"]["index"].as_u64();
    assert_eq!(part(&engine), None);
    press(&window, "Start the show");
    settle(&window, &engine);
    assert_eq!(part(&engine), Some(0));
    press(&window, "Next part");
    settle(&window, &engine);
    assert_eq!(part(&engine), Some(1));
    press(&window, "Stop the plan");
    settle(&window, &engine);
    assert_eq!(part(&engine), None);
    press(&window, "Remove part 5");
    settle(&window, &engine);
    assert_eq!(engine.settings().plan.len(), 4);

    // Adding a phone
    press(&window, "Phones");
    press(&window, "Add a phone");
    settle(&window, &engine);
    missing.extend(nameless(&window, "Phones › Add a phone"));

    missing.dedup();
    assert!(
        missing.is_empty(),
        "{} controls Narrator can't name:\n{}",
        missing.len(),
        missing.join("\n")
    );
}
