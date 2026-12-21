//! The page list (plan 6.108): every page has a unique id, a name and an icon; a page of
//! a module switched off is hidden, and the palette goes only to pages that show.

use deck_core::deck::{parse, Settings};
use deck_core::modules::{self, MODULES};
use deck_core::pages::{find, is_group, landing, picked, title, under, visible, Shows, PAGES};

fn ids(settings: &Settings) -> Vec<&'static str> {
    visible(settings).iter().map(|page| page.id).collect()
}

#[test]
fn every_page_is_unique_named_and_tied_to_a_real_module() {
    for (at, page) in PAGES.iter().enumerate() {
        assert!(
            !page.name.is_empty() && !page.icon.is_empty(),
            "{}",
            page.id
        );
        assert!(
            PAGES[..at].iter().all(|before| before.id != page.id),
            "{} twice",
            page.id
        );
        let module = match page.shows {
            Shows::Always => None,
            Shows::Module(module) => Some(module),
            Shows::Switch(switch) => {
                let module = modules::module_of_switch(switch);
                assert!(modules::finer(module).contains(&switch), "{switch}");
                Some(module)
            }
        };
        if let Some(module) = module {
            let known = MODULES.iter().find(|m| m.id == module);
            assert!(known.is_some_and(|m| !m.always_on), "{module}");
        }
        assert_eq!(find(page.id), Some(page));
        assert!(!page.start || !page.parent.is_empty(), "{}", page.id);
        // A page under a group follows it, and a group is never under another
        if let Some(group) = find(page.parent) {
            assert!(is_group(group) && group.parent.is_empty(), "{}", page.id);
            let at_group = PAGES.iter().position(|p| p.id == group.id).unwrap();
            assert!(PAGES[at_group + 1..at].iter().all(|p| p.parent == group.id));
        }
    }
    // The end of the sidebar comes after the rest
    let first_end = PAGES.iter().position(|page| page.end).unwrap();
    assert!(PAGES[first_end..].iter().all(|page| page.end));
}

#[test]
fn every_page_shows_with_every_module_on_in_the_sidebars_order() {
    assert_eq!(
        ids(&Settings::default()),
        [
            "home",
            "deck",
            "sounds",
            "streaming",
            "plan",
            "chat",
            "giveaway",
            "after",
            "stats",
            "routines",
            "phones",
            "settings",
            "about"
        ]
    );
    assert_eq!(
        under("streaming").map(|page| page.id).collect::<Vec<_>>(),
        ["plan", "chat", "giveaway", "after"]
    );
}

#[test]
fn a_module_switched_off_hides_its_page_and_the_palette_cannot_go_there() {
    let settings = Settings {
        modules_off: vec!["streaming".into(), "sounds".into()],
        ..Settings::default()
    };
    assert_eq!(
        ids(&settings),
        ["home", "deck", "stats", "routines", "phones", "settings", "about"]
    );
    assert_eq!(picked(&settings, "page:after"), None);
    assert_eq!(picked(&settings, "page:streaming"), None);
    assert_eq!(picked(&settings, "page:sounds"), None);
    assert_eq!(
        picked(&settings, "page:deck").map(|page| page.id),
        Some("deck")
    );
    assert_eq!(picked(&settings, "deck"), None);
    assert_eq!(picked(&settings, "page:nowhere"), None);
}

fn hiding(switches: &[&str]) -> Settings {
    Settings {
        hidden_modules: switches.iter().map(|switch| switch.to_string()).collect(),
        ..Settings::default()
    }
}

#[test]
fn each_streaming_switch_hides_its_own_page_and_the_last_one_the_group() {
    for (switch, page) in [
        ("plan", "plan"),
        ("chat", "chat"),
        ("giveaway", "giveaway"),
        ("chapters", "after"),
    ] {
        let settings = hiding(&[switch]);
        assert!(!ids(&settings).contains(&page), "{switch}");
        assert!(ids(&settings).contains(&"streaming"), "{switch}");
        assert_eq!(picked(&settings, &format!("page:{page}")), None);
    }
    // Chat on your screen has no page of its own here
    let others = hiding(&["overlay"]);
    assert_eq!(ids(&others), ids(&Settings::default()));
    // Chat off takes the Giveaway page with it, since entries come from chat
    let chat_off = hiding(&["chat"]);
    assert!(!ids(&chat_off).contains(&"giveaway"));
    // Every page off: the group goes too
    let none = hiding(&["plan", "chat", "chapters"]);
    assert_eq!(
        ids(&none),
        ["home", "deck", "sounds", "stats", "routines", "phones", "settings", "about"]
    );
    assert_eq!(picked(&none, "page:streaming"), None);
    // The Show plan works through OBS, so a deck without OBS has no Show plan page
    let no_obs = Settings {
        use_obs: false,
        ..Settings::default()
    };
    assert!(!ids(&no_obs).contains(&"plan"));
    assert!(ids(&no_obs).contains(&"chat"));
}

#[test]
fn the_top_bar_names_a_page_with_its_group() {
    assert_eq!(title("after"), "Streaming › Chapters");
    assert_eq!(title("plan"), "Streaming › Show plan");
    assert_eq!(title("chat"), "Streaming › Chat");
    assert_eq!(title("giveaway"), "Streaming › Giveaway");
    assert_eq!(title("streaming"), "Streaming");
    assert_eq!(title("deck"), "Deck");
    assert_eq!(title("nowhere"), "");
}

#[test]
fn opening_a_group_lands_on_the_page_last_used_else_chapters_else_its_first() {
    let all = Settings::default();
    assert_eq!(
        landing(&all, "streaming", ""),
        "after",
        "Chapters the first time"
    );
    assert_eq!(landing(&all, "streaming", "chat"), "chat");
    assert_eq!(landing(&all, "streaming", "plan"), "plan");
    // A last page from somewhere else doesn't count
    assert_eq!(landing(&all, "streaming", "deck"), "after");
    assert_eq!(landing(&all, "deck", "after"), "deck");
    assert_eq!(landing(&all, "chat", ""), "chat");
    // Chapters off: the first page that shows; a page off opens a page beside it
    let off = hiding(&["chapters"]);
    assert_eq!(landing(&off, "streaming", "after"), "plan");
    assert_eq!(landing(&off, "after", ""), "plan");
    assert_eq!(landing(&hiding(&["chat"]), "streaming", "chat"), "after");
    // Nothing left to show: Home, never a hidden page
    let none = hiding(&["plan", "chat", "chapters"]);
    assert_eq!(landing(&none, "streaming", "chat"), "home");
    assert_eq!(landing(&none, "after", ""), "home");
    let sounds_off = Settings {
        modules_off: vec!["sounds".into()],
        ..Settings::default()
    };
    assert_eq!(landing(&sounds_off, "sounds", ""), "home");
    assert_eq!(landing(&all, "nowhere", ""), "home");
}

#[test]
fn which_groups_are_folded_is_kept_and_an_unknown_one_is_dropped() {
    let mut settings = Settings::default();
    assert!(settings.closed_groups.is_empty(), "groups start open");
    settings.closed_groups = vec!["streaming".into()];
    let data = settings.to_json();
    assert_eq!(parse(&data).unwrap().settings.closed_groups, ["streaming"]);
    let mut data = data;
    data["closedGroups"] = serde_json::json!(["streaming", "deck", "nowhere"]);
    assert_eq!(parse(&data).unwrap().settings.closed_groups, ["streaming"]);
}

#[test]
fn an_old_settings_file_shows_exactly_the_pages_it_showed_before() {
    const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let text =
        std::fs::read_to_string(format!("{ROOT}/tests/vectors/decks/current-app.json")).unwrap();
    let data: serde_json::Value = serde_json::from_str(&text).unwrap();
    let settings = parse(&data).unwrap().settings;
    assert_eq!(ids(&settings), ids(&Settings::default()));
    // Every new switch starts on
    for switch in ["plan", "chat", "overlay", "giveaway", "chapters"] {
        assert!(modules::shows(&settings, switch), "{switch}");
    }
}

#[test]
fn each_page_switch_names_its_page_and_a_link_to_a_page_that_is_off_says_so() {
    use deck_core::pages::{is_off, of_switch};
    assert_eq!(of_switch("plan").map(|page| page.id), Some("plan"));
    assert_eq!(of_switch("chat").map(|page| page.id), Some("chat"));
    assert_eq!(of_switch("chapters").map(|page| page.id), Some("after"));
    for switch in ["obs", "overlay", "alerts"] {
        assert!(of_switch(switch).is_none(), "{switch} has no page");
    }
    let chat_off = hiding(&["chat"]);
    assert!(is_off(&chat_off, "chat"));
    assert!(!is_off(&chat_off, "plan") && !is_off(&chat_off, "home"));
    assert!(
        !is_off(&chat_off, "streaming"),
        "a group is never a place of its own"
    );
    assert!(!is_off(&chat_off, "nowhere"));
    assert_eq!(
        landing(&hiding(&["plan"]), "plan", ""),
        "chat",
        "the next page that is on"
    );
    assert_eq!(landing(&chat_off, "chat", "plan"), "after");
    assert_eq!(
        landing(&hiding(&["chapters"]), "after", ""),
        "plan",
        "going round"
    );
    assert_eq!(landing(&hiding(&["chat", "chapters"]), "chat", ""), "plan");
    let all_off = hiding(&["plan", "chat", "chapters"]);
    assert!(is_off(&all_off, "after"));
    assert_eq!(landing(&all_off, "after", ""), "home");
}
