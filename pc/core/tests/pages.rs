//! The page list (plan 6.108): every page has a unique id, a name and an icon; a page of
//! a module switched off is hidden, and the palette goes only to pages that show.

use deck_core::deck::Settings;
use deck_core::modules::MODULES;
use deck_core::pages::{find, picked, visible, Shows, PAGES};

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
        if let Shows::Module(module) = page.shows {
            let known = MODULES.iter().find(|m| m.id == module);
            assert!(known.is_some_and(|m| !m.always_on), "{module}");
        }
        assert_eq!(find(page.id), Some(page));
    }
    // The end of the sidebar comes after the rest
    let first_end = PAGES.iter().position(|page| page.end).unwrap();
    assert!(PAGES[first_end..].iter().all(|page| page.end));
}

#[test]
fn every_page_shows_with_every_module_on_in_the_sidebars_order() {
    assert_eq!(
        ids(&Settings::default()),
        ["home", "deck", "sounds", "after", "routines", "phones", "settings", "about"]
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
        ["home", "deck", "routines", "phones", "settings", "about"]
    );
    assert_eq!(picked(&settings, "page:after"), None);
    assert_eq!(picked(&settings, "page:sounds"), None);
    assert_eq!(
        picked(&settings, "page:deck").map(|page| page.id),
        Some("deck")
    );
    assert_eq!(picked(&settings, "deck"), None);
    assert_eq!(picked(&settings, "page:nowhere"), None);
}
