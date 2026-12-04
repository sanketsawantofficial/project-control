use deck_core::deck::{self, Action, Key, Page, Profile, Settings};
use deck_core::{share, store};

fn decks() -> Settings {
    let scene = Key::new("Gameplay", Action::new("scene", &[("name", "Gameplay")]));
    let zoom = Key::new("Zoom", Action::new("hotkey", &[("keys", "ctrl+alt+z")]));
    let mut settings = Settings {
        profiles: vec![
            Profile::new("Streaming", vec![Page::new("Main", vec![scene])]),
            Profile::new("Meetings", vec![Page::new("Main", vec![zoom])]),
        ],
        ..Default::default()
    };
    settings.profiles[0].on_live = true;
    settings
}

#[test]
fn a_deck_file_holds_decks_only() {
    let file = share::export(&decks(), Some(1));
    let names: Vec<&str> = file
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert!(
        names
            .iter()
            .all(|n| ["version", "kind", "profiles", "active"].contains(n)),
        "{names:?}"
    );
    assert_eq!(file["profiles"].as_array().unwrap().len(), 1);
    assert_eq!(
        share::export(&decks(), None)["profiles"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn adding_decks_renames_clashes_and_names_keys_to_check() {
    let mut here = decks();
    let bytes = serde_json::to_vec(&share::export(&decks(), None)).unwrap();
    let incoming = share::read(&bytes, &here).unwrap();
    assert_eq!(
        incoming.summary,
        [
            "Streaming 2: 1 page, 1 key (was Streaming)",
            "Meetings 2: 1 page, 1 key (was Meetings)"
        ]
    );
    assert_eq!(incoming.to_check, ["Meetings 2 › Zoom"]);
    assert!(
        !incoming.decks[0].on_live,
        "the live deck stays this PC's own"
    );
    share::add(&mut here, incoming);
    assert_eq!(here.profiles.len(), 4);
    deck::parse(&here.to_json()).expect("every id is still unique");
}

#[test]
fn a_file_that_isnt_decks_says_so() {
    assert!(share::read(b"hello", &decks()).is_err());
}

#[test]
fn backups_keep_a_week_of_automatic_copies_and_every_kept_one() {
    let folder = std::env::temp_dir().join(format!("deck-backups-{}", deck::new_id()));
    let path = folder.join("deck.json");
    assert!(store::wants_daily_backup(&path));
    store::back_up(&path, &decks(), false).unwrap();
    for _ in 0..9 {
        store::back_up(&path, &decks(), true).unwrap();
    }
    let all = store::backups(&path);
    assert_eq!(all.iter().filter(|b| b.auto).count(), store::AUTO_BACKUPS);
    assert_eq!(all.iter().filter(|b| !b.auto).count(), 1);
    assert!(!store::wants_daily_backup(&path));
    assert!(all[0].when.ends_with("UTC"));
    let back = store::read_backup(&all[0].path).unwrap();
    assert_eq!(back.profiles.len(), 2);
    let _ = std::fs::remove_dir_all(folder);
}
