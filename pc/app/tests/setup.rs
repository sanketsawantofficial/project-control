//! Settings changes, each on a copy and saved at once: Panic's steps, Mic Guard, the
//! person's name, the chats.

use deck_app::setup::*;
use deck_core::deck::{self, Action, Settings};

fn panic_deck() -> Settings {
    Settings {
        panic: vec![
            Action::new("mute", &[("source", "Mic/Aux")]),
            Action::new("scene", &[("name", "BRB"), ("transition", "cut")]),
            Action::new("hide", &[("source", "Webcam")]),
        ],
        ..Settings::default()
    }
}

/// Every change must leave a deck file the app reads back.
fn still_valid(settings: &Settings) {
    deck::parse(&settings.to_json()).expect("a deck the app reads");
}

#[test]
fn the_safe_scene_is_cut_to_first() {
    let mut settings = panic_deck();
    assert_eq!(safe_scene(&settings).as_deref(), Some("BRB"));
    set_safe_scene(&mut settings, Some("Starting soon"));
    assert_eq!(
        settings.panic[0],
        Action::new("scene", &[("name", "Starting soon"), ("transition", "cut")])
    );
    assert_eq!(settings.panic.iter().filter(|s| s.id == "scene").count(), 1);
    set_safe_scene(&mut settings, None);
    assert_eq!(safe_scene(&settings), None);
    still_valid(&settings);
}

#[test]
fn panic_mutes_are_switched_one_source_at_a_time() {
    let mut settings = panic_deck();
    assert!(panic_mutes(&settings, "Mic/Aux"));
    assert!(!panic_mutes(&settings, "Desktop Audio"));
    set_panic_mute(&mut settings, "Desktop Audio", true);
    set_panic_mute(&mut settings, "Desktop Audio", true); // twice is once
    assert_eq!(
        settings
            .panic
            .iter()
            .filter(|s| s.field("source") == Some("Desktop Audio"))
            .count(),
        1
    );
    set_panic_mute(&mut settings, "Mic/Aux", false);
    assert!(!panic_mutes(&settings, "Mic/Aux"));
    still_valid(&settings);
}

#[test]
fn panic_steps_the_switches_dont_cover_are_listed_in_words() {
    let mut settings = panic_deck();
    let others = other_panic_steps(&settings, &["Mic/Aux", "Desktop Audio"]);
    assert_eq!(others, [(2, "Hide a source: Webcam".to_string())]);
    remove_panic_step(&mut settings, 2);
    assert!(other_panic_steps(&settings, &["Mic/Aux"]).is_empty());
    remove_panic_step(&mut settings, 9); // nothing there: nothing happens
    still_valid(&settings);
}

#[test]
fn mic_guard_changes_stay_within_what_the_file_allows() {
    let mut settings = Settings::default();
    set_guard_on(&mut settings, false);
    assert!(!settings.mic_guard.on);
    set_guard_source(&mut settings, " Desk mic ");
    assert_eq!(settings.mic_guard.source, "Desk mic");
    set_silent_minutes(&mut settings, 5.0).unwrap();
    assert!(set_silent_minutes(&mut settings, 3.5).is_err());
    set_talk_seconds(&mut settings, 2.0).unwrap();
    assert!(set_talk_seconds(&mut settings, 60.0).is_err());
    set_threshold(&mut settings, 0.0);
    assert_eq!(settings.mic_guard.threshold_db, QUIETEST_DB);
    set_threshold(&mut settings, 1.0);
    assert_eq!(settings.mic_guard.threshold_db, LOUDEST_DB);
    set_threshold(&mut settings, 0.5);
    assert_eq!(settings.mic_guard.threshold_db, -40.0);
    assert!((threshold_share(&settings) - 0.5).abs() < 1e-9);
    still_valid(&settings);
}

#[test]
fn the_meter_and_the_words_read_plainly() {
    assert_eq!(level_share(-100.0), 0.0);
    assert_eq!(level_share(0.0), 1.0);
    assert!((level_share(-35.0) - 0.5).abs() < 1e-9);
    assert_eq!(minutes_words(1.0), "1 minute");
    assert_eq!(minutes_words(2.0), "2 minutes");
    assert_eq!(seconds_words(3.0), "3 seconds");
}

#[test]
fn the_name_is_plain_and_short_and_may_be_empty() {
    let mut settings = Settings::default();
    set_name(&mut settings, "  Riya   S ").unwrap();
    assert_eq!(settings.me_name, "Riya S");
    assert!(set_name(&mut settings, &"x".repeat(41)).is_err());
    set_name(&mut settings, "").unwrap();
    assert_eq!(settings.me_name, "");
    set_me_color(&mut settings, "teal").unwrap();
    assert!(set_me_color(&mut settings, "red").is_err());
    still_valid(&settings);
}

#[test]
fn chats_are_kept_as_typed_and_reach_the_saved_file() {
    let mut settings = Settings::default();
    set_chat(&mut settings, "twitch", "  riya ").unwrap();
    set_chat(&mut settings, "youtube", "https://youtu.be/dQw4w9WgXcQ").unwrap();
    set_chat(&mut settings, "kick", "riya_k").unwrap();
    assert_eq!(settings.chat_twitch, "riya");
    assert!(set_chat(&mut settings, "kick", "two words").is_err());
    assert!(set_chat(&mut settings, "facebook", "riya").is_err());
    assert_eq!(settings.chat_kick, "riya_k");
    let saved = deck::parse(&settings.to_json()).unwrap().settings;
    assert_eq!(saved.chat_youtube, "https://youtu.be/dQw4w9WgXcQ");
    assert_eq!(saved.chat_kick, "riya_k");
    set_chat(&mut settings, "twitch", "").unwrap();
    assert_eq!(settings.chat_twitch, "");
}

#[test]
fn the_panic_list_groups_steps_the_way_they_run() {
    use deck_core::actions::{panic_actions, panic_runs_at_once, PANIC_AT_ONCE};
    // Every step the runner batches is one Panic may take, and the rest run after
    for id in PANIC_AT_ONCE {
        assert!(panic_actions().any(|each| each == id), "{id}");
    }
    assert!(panic_runs_at_once("hide"));
    assert!(!panic_runs_at_once("record.stop"));
    let kinds = panic_kinds();
    let needs = panic_kind_needs();
    assert_eq!(kinds.len(), needs.len());
    let at = |label: &str| kinds.iter().position(|kind| kind == label).unwrap();
    assert_eq!(needs[at("Hide a source")], "source");
}

#[test]
fn panic_steps_move_up_and_down_and_stay_in_the_file() {
    let mut settings = panic_deck();
    swap_panic_steps(&mut settings, 2, 1);
    assert_eq!(settings.panic[1].id, "hide");
    swap_panic_steps(&mut settings, 0, 9); // nothing there: nothing happens
    assert_eq!(settings.panic[0].id, "mute");
    still_valid(&settings);
}

#[test]
fn the_safe_scene_is_only_suggested() {
    let scenes: Vec<String> = ["Gameplay", "Be Right Back", "BRB"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(
        suggest_safe_scene(&scenes).as_deref(),
        Some("Be Right Back")
    );
    assert_eq!(suggest_safe_scene(&["Gameplay".to_string()]), None);
    let settings = Settings::default();
    // Suggesting changes nothing in the file
    assert_eq!(settings.panic, Settings::default().panic);
}

#[test]
fn settings_checks_the_call_and_chat_apps_on_this_pc() {
    // Final design, Settings: other apps: Teams, Zoom, Discord and Slack with Check
    use deck_core::laptop::InstalledApp;
    let installed = vec![
        InstalledApp {
            name: "Zoom Workplace".into(),
            path: "zoom.lnk".into(),
        },
        InstalledApp {
            name: "Discord".into(),
            path: "discord.lnk".into(),
        },
    ];
    let running = vec!["Discord.exe".to_string(), "ms-teams.exe".to_string()];
    let checks = deck_app::setup::call_app_checks(&running, &installed);
    let rows: Vec<(&str, bool)> = checks.iter().map(|c| (c.name.as_str(), c.ok)).collect();
    // Teams is open though not in the Start menu list; Slack is neither, so it's left out
    assert_eq!(rows, [("Teams", true), ("Zoom", false), ("Discord", true)]);
    assert_eq!(
        checks[1].words,
        "Not open now: its keys work once it's open"
    );
}

#[test]
fn a_ready_made_panic_sets_its_switches_and_keeps_your_own_steps() {
    use deck_app::setup::{panic_mutes, start_panic};
    let mut settings = Settings {
        panic: vec![Action::new("record.stop", &[])],
        ..Settings::default()
    };
    start_panic(&mut settings, "all", "Mic", "Desktop", Some("BRB"));
    let scene = |s: &Settings| {
        s.panic
            .iter()
            .find(|step| step.id == "scene")
            .and_then(|step| step.field("name").map(String::from))
    };
    assert_eq!(scene(&settings).as_deref(), Some("BRB"));
    assert!(panic_mutes(&settings, "Mic") && panic_mutes(&settings, "Desktop"));
    // The scene set stays, even when another one is suggested
    start_panic(
        &mut settings,
        "scene",
        "Mic",
        "Desktop",
        Some("Starting soon"),
    );
    assert_eq!(scene(&settings).as_deref(), Some("BRB"));
    assert!(!panic_mutes(&settings, "Mic") && !panic_mutes(&settings, "Desktop"));
    start_panic(&mut settings, "mute", "Mic", "", None);
    assert_eq!(scene(&settings), None);
    assert!(panic_mutes(&settings, "Mic"));
    assert!(settings.panic.iter().any(|step| step.id == "record.stop"));
}
