//! Help for each page (plan 6.66): every page has it, and every guide it opens exists.

use deck_app::help::{guide_url, topic, SETTINGS, TOPICS};

#[test]
fn every_page_has_help_and_its_guide_exists() {
    for page in [
        "home", "deck", "sounds", "plan", "chat", "giveaway", "after", "stats", "routines",
        "phones", "settings", "about",
    ] {
        assert_eq!(topic(page, false, usize::MAX).page, page);
    }
    assert_eq!(topic("deck", true, 0).page, "edit");
    // Each item of Settings' list has its own, under the name the list shows
    let slint = include_str!("../ui/settings.slint");
    let cats = slint
        .split("property <[string]> cats: [")
        .nth(1)
        .and_then(|rest| rest.split(']').next())
        .expect("Settings has its list");
    let names: Vec<&str> = cats
        .split(", ")
        .map(|name| name.trim_matches('"'))
        .collect();
    assert_eq!(
        names.len(),
        SETTINGS.len() + 1,
        "and About, which is a page"
    );
    for (index, name) in names.iter().take(SETTINGS.len()).enumerate() {
        assert_eq!(topic("settings", false, index).title, *name);
    }
    let docs = concat!(env!("CARGO_MANIFEST_DIR"), "/../../site/src/docs/");
    for topic in TOPICS {
        let file = format!("{docs}{}.md", topic.guide);
        assert!(std::path::Path::new(&file).exists(), "{file}");
        assert!(guide_url(topic).ends_with(".html"));
        assert!(!topic.words.is_empty() && topic.words.len() <= 5);
    }
}
