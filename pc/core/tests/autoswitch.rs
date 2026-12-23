use deck_core::autoswitch::{app_name, AutoSwitch};
use deck_core::deck::{Hours, Page, Profile, Settings};

fn decks() -> Settings {
    let mut streaming = Profile::new("Streaming", vec![Page::new("Main", vec![])]);
    streaming.on_live = true;
    let mut calls = Profile::new("Calls", vec![Page::new("Main", vec![])]);
    calls.apps = vec!["zoom.exe".into()];
    let mut work = Profile::new("Work", vec![Page::new("Main", vec![])]);
    work.hours = Some(Hours {
        days: vec![0, 1, 2, 3, 4],
        start: "09:00".into(),
        end: "17:00".into(),
    });
    Settings {
        profiles: vec![streaming, calls, work],
        active: 0,
        ..Default::default()
    }
}

fn using(settings: &mut Settings, name: &str) {
    settings.active = settings
        .profiles
        .iter()
        .position(|p| p.name == name)
        .unwrap();
}

#[test]
fn a_program_in_front_brings_its_deck_once() {
    let mut settings = decks();
    let mut auto = AutoSwitch::new();
    let switch = auto.front_changed(&settings, "Zoom.exe").unwrap();
    assert_eq!(switch.deck, "Calls");
    assert_eq!(switch.words, "Calls deck: Zoom is in front");
    using(&mut settings, "Streaming"); // picked by hand: stays until something new
    assert_eq!(auto.front_changed(&settings, "zoom.exe"), None);
    assert_eq!(auto.front_changed(&settings, "notepad.exe"), None);
}

#[test]
fn closing_the_program_brings_the_deck_from_before_back() {
    let mut settings = decks();
    settings.profiles[2].apps = vec!["code.exe".into()];
    let open = |apps: &[&str]| -> Vec<String> { apps.iter().map(|a| a.to_string()).collect() };
    let mut auto = AutoSwitch::new();
    assert!(!auto.waits_for_a_close());
    auto.front_changed(&settings, "zoom.exe").unwrap();
    using(&mut settings, "Calls");
    assert!(auto.waits_for_a_close());
    let both = open(&["explorer.exe", "Zoom.exe", "Code.exe"]);
    assert_eq!(auto.open_now(&settings, &both), None, "Zoom is still open");
    assert_eq!(auto.open_now(&settings, &[]), None, "no list says nothing");
    // On to another program's deck, and both closed: the first deck comes back
    auto.front_changed(&settings, "code.exe").unwrap();
    using(&mut settings, "Work");
    let back = auto.open_now(&settings, &open(&["explorer.exe"])).unwrap();
    assert_eq!(back.deck, "Streaming");
    assert_eq!(back.words, "Streaming deck: VS Code closed");
    assert!(!auto.waits_for_a_close());
    // Another deck picked by hand meanwhile stays
    using(&mut settings, "Streaming");
    auto.front_changed(&settings, "zoom.exe").unwrap();
    using(&mut settings, "Work");
    assert_eq!(auto.open_now(&settings, &open(&["explorer.exe"])), None);
    assert!(!auto.waits_for_a_close());
}

#[test]
fn a_program_never_takes_the_live_deck_away_mid_stream() {
    let mut settings = decks();
    let mut auto = AutoSwitch::new();
    auto.live_changed(&settings, true); // Streaming is up already
    assert_eq!(auto.front_changed(&settings, "zoom.exe"), None);
    // Off air, it comes up as ever
    auto.live_changed(&settings, false);
    auto.front_changed(&settings, "notepad.exe");
    assert!(auto.front_changed(&settings, "zoom.exe").is_some());
    // Live with a deck picked by hand that isn't the live one: a program may bring its own
    using(&mut settings, "Work");
    auto.live_changed(&settings, true);
    auto.front_changed(&settings, "notepad.exe");
    assert!(auto.front_changed(&settings, "zoom.exe").is_some());
}

#[test]
fn going_live_brings_the_live_deck_and_ending_puts_the_last_one_back() {
    let mut settings = decks();
    using(&mut settings, "Calls");
    let mut auto = AutoSwitch::new();
    assert_eq!(
        auto.live_changed(&settings, true).unwrap().deck,
        "Streaming"
    );
    using(&mut settings, "Streaming");
    let back = auto.live_changed(&settings, false).unwrap();
    assert_eq!(
        (back.deck.as_str(), back.words.as_str()),
        ("Calls", "Calls deck: the stream ended")
    );
}

#[test]
fn a_deck_changed_by_hand_while_live_stays() {
    let mut settings = decks();
    using(&mut settings, "Calls");
    let mut auto = AutoSwitch::new();
    auto.live_changed(&settings, true);
    using(&mut settings, "Work");
    assert_eq!(auto.live_changed(&settings, false), None);
}

#[test]
fn working_hours_start_and_end_but_never_while_live() {
    let mut settings = decks();
    let mut auto = AutoSwitch::new();
    assert_eq!(auto.hours_tick(&settings, 0, 8 * 60), None);
    let start = auto.hours_tick(&settings, 0, 9 * 60).unwrap();
    assert_eq!(start.words, "Work deck: working hours");
    using(&mut settings, "Work");
    let end = auto.hours_tick(&settings, 0, 17 * 60).unwrap();
    assert_eq!(end.deck, "Streaming");
    // Saturday: not a working day
    assert_eq!(auto.hours_tick(&settings, 5, 10 * 60), None);
    // Live: the live deck wins
    let mut live = AutoSwitch::new();
    live.live_changed(&settings, true);
    live.hours_tick(&settings, 1, 8 * 60);
    assert_eq!(live.hours_tick(&settings, 1, 10 * 60), None);
}

#[test]
fn programs_have_names_people_know() {
    assert_eq!(app_name("ms-teams.exe"), "Teams");
    assert_eq!(app_name("Notepad.exe"), "Notepad");
}
