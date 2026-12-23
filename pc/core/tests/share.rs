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
            .all(|n| ["version", "kind", "profiles", "active", "madeWith"].contains(n)),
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
    share::add(&mut here, incoming, false);
    assert_eq!(here.profiles.len(), 4);
    deck::parse(&here.to_json()).expect("every id is still unique");
}

#[test]
fn a_file_that_isnt_decks_says_so() {
    assert!(share::read(b"hello", &decks()).is_err());
}

#[test]
fn backups_keep_two_automatic_copies_and_every_kept_one() {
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
    // On this PC's own clock, never the UTC of the file's name
    let now = chrono::Local::now();
    let minute = |t: chrono::DateTime<chrono::Local>| t.format("%-d %b %Y, %H:%M").to_string();
    assert!(
        [now, now - chrono::Duration::minutes(1)]
            .map(minute)
            .contains(&all[0].when),
        "{}",
        all[0].when
    );
    let back = store::read_backup(&all[0].path).unwrap();
    assert_eq!(back.profiles.len(), 2);
    assert_eq!(
        store::AUTO_BACKUPS,
        2,
        "the owner asked for at most two (plan 6.75a)"
    );
    // One can be deleted; a file outside the backups can't be
    let kept = all.iter().find(|b| !b.auto).unwrap().path.clone();
    store::remove_backup(&path, &kept).unwrap();
    assert_eq!(store::backups(&path).len(), store::AUTO_BACKUPS);
    assert!(store::remove_backup(&path, &path).is_err());
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn an_added_decks_bar_pins_still_point_at_their_keys() {
    let mut settings = decks();
    let id = settings.profiles[0].pages[0].keys[0].id.clone();
    settings.profiles[0].bar = vec![deck::Pin::Link(id.clone())];
    let bytes = serde_json::to_vec(&share::export(&settings, Some(0))).unwrap();
    let incoming = share::read(&bytes, &settings).unwrap();
    let profile = &incoming.decks[0];
    let new_id = &profile.pages[0].keys[0].id;
    assert_ne!(new_id, &id, "an added key gets a fresh id");
    assert_eq!(profile.bar.len(), 1);
    match &profile.bar[0] {
        deck::Pin::Link(link) => assert_eq!(link, new_id, "the pin follows its key"),
        other => panic!("expected a link, got {other:?}"),
    }
    let shown = profile.bar_keys(0);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].label, "Gameplay");
}

#[test]
fn every_deck_takes_the_routines_and_they_come_back_off() {
    use deck_core::routines::{Routine, When};
    let mut here = decks();
    here.routines.push(Routine {
        id: deck::new_id(),
        name: "When I go live, start recording".into(),
        on: true,
        when: When::GoLive,
        steps: vec![Action::new("record.start", &[])],
        waits_while_live: false,
    });
    assert!(
        share::export(&here, Some(0)).get("routines").is_none(),
        "one deck travels alone"
    );
    let bytes = serde_json::to_vec(&share::export(&here, None)).unwrap();
    let incoming = share::read(&bytes, &decks()).unwrap();
    assert_eq!(incoming.routines.len(), 1);
    assert!(!incoming.routines[0].on, "off until the person looks");
    assert_ne!(incoming.routines[0].id, here.routines[0].id);
    assert_eq!(
        incoming.summary.last().unwrap(),
        "1 routine, off until you turn it on in Routines"
    );
    let mut there = decks();
    share::add(&mut there, incoming, false);
    assert_eq!(there.routines.len(), 1);
}

#[test]
fn a_file_from_a_newer_app_names_the_update_it_needs() {
    let mut file = share::export(&decks(), None);
    assert_eq!(file["madeWith"], deck_core::VERSION);
    file["version"] = serde_json::json!(999);
    file["madeWith"] = serde_json::json!("9.9.9");
    let problem = share::read(&serde_json::to_vec(&file).unwrap(), &decks()).unwrap_err();
    assert!(problem.contains("9.9.9"), "{problem}");
    assert!(problem.contains("Update this app"), "{problem}");
    file.as_object_mut().unwrap().remove("madeWith");
    let problem = share::read(&serde_json::to_vec(&file).unwrap(), &decks()).unwrap_err();
    assert!(problem.contains("a newer"), "{problem}");
}

#[test]
fn a_deck_that_needs_a_module_thats_off_asks_to_turn_it_on() {
    let game = Key::new("Clip it", Action::new("replay.save", &[]));
    let mut from = decks();
    from.profiles[0].pages[0].keys.push(game);
    let bytes = serde_json::to_vec(&share::export(&from, Some(0))).unwrap();
    let mut here = decks();
    here.modules_off = vec!["streaming".into()];
    let incoming = share::read(&bytes, &here).unwrap();
    assert_eq!(incoming.modules_off, ["streaming"]);
    assert_eq!(share::modules_words(&incoming), "Streaming");
    let mut kept = here.clone();
    share::add(&mut kept, incoming.clone(), false);
    assert_eq!(
        kept.modules_off,
        ["streaming"],
        "left off when the person says so"
    );
    share::add(&mut here, incoming, true);
    assert!(
        here.modules_off.is_empty(),
        "turned on when the person says so"
    );
}
