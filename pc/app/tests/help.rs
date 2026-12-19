//! Help for each page (plan 6.66): every page has it, and every guide it opens exists.

use deck_app::help::{guide_url, topic, TOPICS};

#[test]
fn every_page_has_help_and_its_guide_exists() {
    for page in [
        "home", "deck", "sounds", "plan", "chat", "giveaway", "after", "stats", "routines",
        "phones", "settings", "about",
    ] {
        assert_eq!(topic(page, false).page, page);
    }
    assert_eq!(topic("deck", true).page, "edit");
    let docs = concat!(env!("CARGO_MANIFEST_DIR"), "/../../site/src/docs/");
    for topic in TOPICS {
        let file = format!("{docs}{}.md", topic.guide);
        assert!(std::path::Path::new(&file).exists(), "{file}");
        assert!(guide_url(topic).ends_with(".html"));
        assert!(!topic.words.is_empty() && topic.words.len() <= 5);
    }
}
