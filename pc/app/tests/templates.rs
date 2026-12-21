use deck_app::editor::Editor;
use deck_app::templates::{template, Found, TEMPLATES};
use deck_core::deck::{parse, Profile, Settings};

fn found() -> Found {
    Found {
        scenes: vec!["Starting soon".into(), "Gameplay".into(), "BRB".into()],
        mic: Some("Mic/Aux".into()),
        desktop: Some("Desktop Audio".into()),
        light: None,
    }
}

/// A settings file with just this template's deck, read back as the app reads files.
fn read_back(profile: Profile) -> Result<(), Vec<String>> {
    let settings = Settings {
        profiles: vec![profile],
        ..Settings::default()
    };
    parse(&settings.to_json())
        .map(|_| ())
        .map_err(|e| e.problems)
}

#[test]
fn every_template_makes_a_deck_that_reads_back_whole() {
    for found in [found(), Found::default()] {
        for template in TEMPLATES {
            let profile = Profile::new(template.name, template.pages(&found));
            assert_eq!(read_back(profile), Ok(()), "{}", template.id);
        }
    }
}

#[test]
fn templates_never_run_a_program_or_open_a_website() {
    for template in TEMPLATES {
        for page in template.pages(&found()) {
            for key in page.keys {
                for step in key.steps() {
                    assert!(
                        !matches!(
                            step.id.as_str(),
                            "app" | "website" | "file" | "folder" | "text"
                        ),
                        "{} has {}",
                        template.id,
                        step.id
                    );
                }
            }
        }
    }
}

#[test]
fn streaming_starts_with_obs_scenes_and_the_mic_obs_names() {
    let streaming = template("streaming").unwrap();
    let preview = streaming.preview(&found());
    assert_eq!(preview[..4], ["Starting soon", "Gameplay", "BRB", "Mic"]);
    let without = streaming.preview(&Found::default());
    assert!(
        !without.contains(&"Mic".to_string()),
        "no mic found: no broken mic key"
    );
    assert!(!without.contains(&"Gameplay".to_string()));
}

#[test]
fn a_deck_from_a_template_is_added_named_and_opened() {
    let mut editor = Editor::new(Settings::default());
    editor.add_deck_from("meetings", "", &found()).unwrap();
    editor.add_deck_from("meetings", "", &found()).unwrap();
    let names: Vec<&str> = editor
        .settings()
        .profiles
        .iter()
        .map(|p| p.name.as_str())
        .collect();
    assert_eq!(names, ["Streaming", "Meetings", "Meetings 2"]);
    assert_eq!(editor.deck, 2);
    assert_eq!(editor.pages()[0].name, "Zoom");
    assert!(editor.add_deck_from("nope", "", &found()).is_err());
}

#[test]
fn a_new_deck_takes_the_name_typed_and_only_streaming_needs_obs() {
    let mut editor = Editor::new(Settings::default());
    editor
        .add_deck_from("work", "  My   desk ", &found())
        .unwrap();
    assert_eq!(editor.settings().profiles.last().unwrap().name, "My desk");
    assert!(editor.add_deck_from("blank", "my desk", &found()).is_err());
    editor
        .add_deck_from("blank", "Empty one", &found())
        .unwrap();
    assert!(editor.pages()[0].keys.is_empty());
    let need: Vec<&str> = deck_app::templates::TEMPLATES
        .iter()
        .filter(|t| t.obs)
        .map(|t| t.id)
        .collect();
    assert_eq!(need, ["streaming"]);
}

#[test]
fn the_first_run_offers_the_decks_for_what_you_picked_first() {
    let ids = |uses: &[&str]| -> Vec<&str> {
        let uses: Vec<String> = uses.iter().map(|u| u.to_string()).collect();
        deck_app::templates::for_uses(&uses)
            .iter()
            .map(|t| t.id)
            .collect()
    };
    assert_eq!(ids(&["gaming"])[0], "gaming");
    assert_eq!(
        ids(&["everyday", "editing"])[..3],
        ["work", "editing", "everyday"]
    );
    assert_eq!(ids(&[]).len(), TEMPLATES.len(), "every deck, none lost");
}

#[test]
fn music_keys_in_a_template_have_their_key_and_name() {
    let everyday = template("everyday").unwrap();
    let pages = everyday.pages(&Found::default());
    let next = pages[0]
        .keys
        .iter()
        .find(|key| key.label == "Next track")
        .expect("a Next track key");
    assert_eq!(next.steps()[0].field("key"), Some("next"));
    assert!(!everyday.obs);
}

#[test]
fn a_starting_deck_picked_in_first_run_has_no_key_switched_off() {
    use deck_core::deck::toggle_use;
    use deck_core::modules::{key_module_off, switch_on_for};
    for template in TEMPLATES.iter().filter(|t| !t.uses.is_empty()) {
        for used in template.uses {
            let mut settings = Settings::default();
            toggle_use(&mut settings, used);
            let profile = Profile::new(template.name, template.pages(&found()));
            switch_on_for(&mut settings, &profile);
            for key in profile.every_key() {
                assert_eq!(
                    key_module_off(key, &settings).map(|m| m.name),
                    None,
                    "{} picked for {used}: {}",
                    template.id,
                    key.label
                );
            }
            // Only what the deck needs comes on: the other modules stay as picked
            assert!(
                !settings.modules_off.is_empty(),
                "{} for {used}",
                template.id
            );
        }
    }
}
