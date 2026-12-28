//! The product modules (plan 6.35): an old file loads with every module on, Core and
//! Safety can never be off, a module off only hides, and every action, pack and template
//! belongs to a module.

use deck_core::actions::{ACTIONS, OLD_ACTIONS, PACKS};
use deck_core::deck::{parse, Settings};
use deck_core::modules::{self, is_on, module_of_action, module_of_use, shows, MODULES};
use serde_json::{json, Value};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

fn read(data: &Value) -> Settings {
    parse(data)
        .unwrap_or_else(|error| panic!("{error}"))
        .settings
}

fn old_file() -> Value {
    let text =
        std::fs::read_to_string(format!("{ROOT}/tests/vectors/decks/current-app.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

#[test]
fn an_old_file_loads_with_every_module_on() {
    let settings = read(&old_file());
    assert!(settings.modules_off.is_empty());
    for module in MODULES {
        assert!(is_on(&settings, module.id), "{} should be on", module.id);
    }
}

#[test]
fn modules_off_round_trip_and_unknown_or_always_on_ids_are_dropped() {
    let mut data = old_file();
    data["modulesOff"] = json!(["gaming", "safety", "core", "nonsense", "editing", "gaming"]);
    let settings = read(&data);
    assert_eq!(settings.modules_off, vec!["gaming", "editing"]);
    assert!(!is_on(&settings, "gaming"));
    assert!(is_on(&settings, "safety"));
    assert!(is_on(&settings, "core"));
    let again = read(&settings.to_json());
    assert_eq!(again.modules_off, settings.modules_off);
}

#[test]
fn core_and_safety_are_always_on_and_eight_modules_in_order() {
    let ids: Vec<_> = MODULES.iter().map(|module| module.id).collect();
    assert_eq!(
        ids,
        [
            "core",
            "safety",
            "streaming",
            "sounds",
            "gaming",
            "work",
            "editing",
            "everyday"
        ]
    );
    let always: Vec<_> = MODULES
        .iter()
        .filter(|m| m.always_on)
        .map(|m| m.id)
        .collect();
    assert_eq!(always, ["core", "safety"]);
    let settings = Settings {
        modules_off: vec!["safety".into(), "core".into()],
        ..Settings::default()
    };
    assert!(is_on(&settings, "safety") && is_on(&settings, "core"));
}

#[test]
fn finer_switches_keep_working_inside_their_module() {
    let mut settings = Settings::default();
    assert!(shows(&settings, "obs") && shows(&settings, "chat"));
    settings.hidden_modules = vec!["chat".into()];
    assert!(!shows(&settings, "chat"));
    assert!(shows(&settings, "plan"));
    settings.modules_off = vec!["streaming".into()];
    assert!(!shows(&settings, "obs") && !shows(&settings, "plan"));
    // Streaming off hides; it never changes Use OBS Studio or Mic Guard's own switch.
    assert!(settings.use_obs);
    assert_eq!(settings.mic_guard.on, Settings::default().mic_guard.on);
    assert_eq!(modules::module_of_switch("games"), "gaming");
    assert_eq!(modules::module_of_switch("alerts"), "work");
    assert_eq!(modules::module_of_switch("shortcuts"), "everyday");
}

#[test]
fn streamings_page_switches_sit_inside_it_and_chat_on_your_screen_and_giveaway_inside_chat() {
    for switch in ["plan", "chat", "overlay", "giveaway", "chapters"] {
        assert_eq!(modules::module_of_switch(switch), "streaming");
        assert!(shows(&Settings::default(), switch), "{switch} starts on");
    }
    let chat_off = Settings {
        hidden_modules: vec!["chat".into()],
        ..Settings::default()
    };
    assert!(
        !shows(&chat_off, "overlay") && !shows(&chat_off, "giveaway"),
        "Chat off takes its overlay and the giveaway with it: entries come from chat"
    );
    assert!(shows(&chat_off, "chapters"));
    let overlay_off = Settings {
        hidden_modules: vec!["overlay".into()],
        ..Settings::default()
    };
    assert!(!shows(&overlay_off, "overlay") && shows(&overlay_off, "chat"));
    let no_obs = Settings {
        use_obs: false,
        ..Settings::default()
    };
    assert!(!shows(&no_obs, "plan"), "the Show plan goes with OBS");
    assert!(shows(&no_obs, "chat") && shows(&no_obs, "chapters"));
    let streaming_off = Settings {
        modules_off: vec!["streaming".into()],
        ..Settings::default()
    };
    for switch in ["plan", "chat", "overlay", "giveaway", "chapters"] {
        assert!(
            !shows(&streaming_off, switch),
            "{switch} goes with Streaming"
        );
    }
    assert!(
        streaming_off.hidden_modules.is_empty(),
        "off hides, never rewrites"
    );
}

#[test]
fn every_action_and_pack_belongs_to_a_module() {
    for action in ACTIONS.iter().chain(OLD_ACTIONS) {
        let id = module_of_action(action.id, action.pack);
        assert!(modules::module(id).is_some(), "{} has no module", action.id);
    }
    assert_eq!(module_of_action("sound", "laptop"), "sounds");
    assert_eq!(module_of_action("obs.scene", "obs"), "streaming");
    for (pack, _) in PACKS {
        let id = module_of_action("", pack);
        assert!(modules::module(id).is_some(), "{pack} has no module");
    }
}

#[test]
fn template_uses_map_to_modules() {
    assert_eq!(module_of_use("streaming"), "streaming");
    assert_eq!(module_of_use("presenting"), "work");
    assert_eq!(module_of_use("editing"), "editing");
    assert_eq!(module_of_use("gaming"), "gaming");
    assert_eq!(module_of_use("everyday"), "everyday");
}

#[test]
fn first_run_picks_turn_the_other_modules_off_and_nothing_picked_keeps_all_on() {
    let mut settings = Settings::default();
    deck_core::deck::toggle_use(&mut settings, "streaming");
    deck_core::deck::toggle_use(&mut settings, "sounds");
    assert_eq!(
        settings.modules_off,
        ["gaming", "work", "editing", "everyday"]
    );
    assert!(is_on(&settings, "safety") && settings.use_obs);
    deck_core::deck::toggle_use(&mut settings, "presenting");
    assert!(is_on(&settings, "work"));
    for id in ["streaming", "sounds", "presenting"] {
        deck_core::deck::toggle_use(&mut settings, id);
    }
    assert!(settings.uses.is_empty() && settings.modules_off.is_empty());
}

#[test]
fn a_key_says_which_page_switch_it_needs_and_turn_on_brings_what_it_sits_inside() {
    use deck_core::deck::{Action, Key};
    let next = Key::new("Next", Action::new("plan.next", &[]));
    let chat = Key::new("Chat on screen", Action::new("float.chat", &[]));
    let scene = Key::new("Gameplay", Action::new("scene", &[("name", "Gameplay")]));
    let all_on = Settings::default();
    for key in [&next, &chat, &scene] {
        assert_eq!(modules::key_off(key, &all_on), None);
    }
    let mut settings = Settings {
        hidden_modules: vec!["plan".into(), "chat".into()],
        ..Settings::default()
    };
    assert_eq!(modules::key_off(&next, &settings), Some("Show plan"));
    assert_eq!(
        modules::key_off(&chat, &settings),
        Some("Chat on your screen"),
        "Chat off takes the overlay key with it"
    );
    assert_eq!(modules::key_off(&scene, &settings), None);
    settings.modules_off = vec!["streaming".into()];
    assert_eq!(
        modules::key_off(&next, &settings),
        Some("Streaming"),
        "the module comes first"
    );
    modules::turn_on(&mut settings, "overlay");
    assert!(shows(&settings, "overlay") && shows(&settings, "chat"));
    assert!(is_on(&settings, "streaming"));
    assert_eq!(
        settings.hidden_modules,
        vec!["plan".to_string()],
        "the Show plan stays as it was"
    );
}

#[test]
fn a_module_counts_the_keys_that_hide_while_it_is_off() {
    // Final design, Settings › Modules: "how many keys hide when a module goes off"
    use deck_core::deck::{Action, Body, Key, Page};
    let mut settings = read(&old_file());
    let before = modules::keys_needing(&settings, "editing");
    let page = &mut settings.profiles[0].pages[0];
    page.keys
        .push(Key::new("Fit", Action::new("resolve.fit", &[])));
    let mut folder = Key::new("More", Action::new("lock", &[]));
    folder.body = Body::Folder(vec![Page::new(
        "Inside",
        vec![Key::new("Blade", Action::new("resolve.blade", &[]))],
    )]);
    page.keys.push(folder);
    // The key on the page and the one inside the folder
    assert_eq!(modules::keys_needing(&settings, "editing"), before + 2);
}
