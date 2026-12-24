//! The window's words, from the engine's view: what each state of Home says, worked out
//! without a window.

use std::sync::Arc;

use chrono::{Local, TimeZone};
use deck_app::view::{LogEntry, ObsView, PhoneView, StreamStats, View};
use deck_app::words::{self, clock, clock_time, greeting, when};
use deck_core::deck::{Action, Key, Page, Profile, Settings};
use deck_core::precheck::Check;
use serde_json::json;

fn check(
    id: &'static str,
    ok: bool,
    words: &str,
    fix: &'static str,
    fix_words: &'static str,
) -> Check {
    Check {
        id,
        ok,
        words: words.into(),
        fix,
        fix_words,
    }
}

fn settings() -> Settings {
    let keys = vec![Key::new("Clip", Action::new("replay.save", &[]))];
    Settings {
        profiles: vec![
            Profile::new("Streaming", vec![Page::new("Main", keys)]),
            Profile::new("Meetings", vec![Page::new("Calls", Vec::new())]),
        ],
        me_name: "Riya".into(),
        ..Settings::default()
    }
}

/// Off air, OBS connected, with the mic muted.
fn off_air() -> View {
    View {
        obs: ObsView {
            connected: true,
            words: "Connected to OBS 32.0.2".into(),
            version: "32.0.2".into(),
            ..ObsView::default()
        },
        state: json!({"type": "state", "obs": "connected", "live": false, "scene": "Starting soon", "mic": "muted", "micName": "Desk mic", "canUndo": false}),
        check: vec![
            check(
                "practice",
                true,
                "Your real OBS, not practice mode.",
                "",
                "",
            ),
            check("mic", false, "Your mic is muted.", "unmute", "Unmute"),
            check("scene", true, "Showing: Starting soon.", "", ""),
            check(
                "replay",
                true,
                "The replay buffer is on: Clip will save.",
                "",
                "",
            ),
            check("micguard", true, "Mic Guard is on.", "", ""),
        ],
        settings: Arc::new(settings()),
        ..View::default()
    }
}

fn evening() -> chrono::DateTime<Local> {
    Local.with_ymd_and_hms(2026, 11, 28, 20, 15, 0).unwrap()
}

#[test]
fn the_greeting_follows_the_hour_and_the_name() {
    assert_eq!(greeting("Riya", 9), "Good morning, Riya");
    assert_eq!(greeting("Riya", 13), "Good afternoon, Riya");
    assert_eq!(greeting(" ", 21), "Good evening");
    assert_eq!(greeting("", 2), "Good evening");
}

#[test]
fn time_on_air_reads_like_a_clock() {
    assert_eq!(clock(0), "0:00");
    assert_eq!(clock(245), "4:05");
    assert_eq!(clock(3802), "1:03:22");
    assert_eq!(clock(-5), "0:00");
}

#[test]
fn when_says_a_time_today_and_a_day_before() {
    let now = evening();
    let today = Local.with_ymd_and_hms(2026, 11, 28, 22, 41, 0).unwrap();
    assert_eq!(when(today.timestamp(), now), "10:41 PM");
    let yesterday = Local.with_ymd_and_hms(2026, 11, 27, 9, 0, 0).unwrap();
    assert_eq!(when(yesterday.timestamp(), now), "Yesterday");
    // A stream that runs past midnight still says its hour
    let after_midnight = Local.with_ymd_and_hms(2026, 7, 16, 0, 40, 0).unwrap();
    let started = Local.with_ymd_and_hms(2026, 7, 15, 23, 5, 0).unwrap();
    assert_eq!(
        clock_time(started.timestamp(), after_midnight),
        deck_core::times::of(&started)
    );
    let long_ago = after_midnight - chrono::Duration::hours(13);
    assert_eq!(
        clock_time(long_ago.timestamp(), after_midnight),
        "Yesterday"
    );
    let before = Local.with_ymd_and_hms(2026, 11, 20, 9, 0, 0).unwrap();
    assert_eq!(when(before.timestamp(), now), "20 Nov");
}

#[test]
fn two_safe_problems_get_one_button_that_fixes_both() {
    let mut view = off_air();
    view.check[3] = check(
        "replay",
        false,
        "The replay buffer is off.",
        "replay",
        "Turn on",
    );
    let home = words::home(&view, evening());
    assert_eq!(home.problems.len(), 2);
    assert_eq!(
        (home.fix.as_str(), home.fix_words.as_str()),
        ("safe", "Fix the safe ones")
    );
}

#[test]
fn off_air_with_one_problem_names_it_and_its_fix() {
    let home = words::home(&off_air(), evening());
    assert_eq!(home.greeting, "Good evening, Riya");
    assert_eq!(
        home.headline,
        "Off air. 1 thing to check before you go live."
    );
    assert_eq!(home.check_title, "Ready to go live?");
    assert_eq!(home.check_summary, "4 of 5 ready. Your mic is muted.");
    assert_eq!((home.check_done, home.check_total), (4, 5));
    assert_eq!(
        (home.fix.as_str(), home.fix_words.as_str()),
        ("unmute", "Unmute")
    );
    assert_eq!(home.problems.len(), 1);
    assert_eq!(home.problems[0].label, "Mic");
    assert_eq!(
        home.problems[0].words, "Your mic is muted",
        "no full stop in a line"
    );
    // Two columns, read across
    let left: Vec<&str> = home.checks_left.iter().map(|c| c.label.as_str()).collect();
    let right: Vec<&str> = home.checks_right.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(left, ["OBS", "Scene", "Mic Guard"]);
    assert_eq!(right, ["Mic", "Replay buffer"]);
    assert_eq!(home.mic, "muted");
    assert_eq!(home.mic_name, "Desk mic");
    assert!(home.stats.is_empty(), "figures only while live");
}

#[test]
fn everything_ready_says_so() {
    let mut view = off_air();
    view.check.retain(|check| check.ok);
    let home = words::home(&view, evening());
    assert_eq!(home.headline, "Off air. Everything is ready when you are.");
    assert_eq!(home.check_summary, "All 4 ready. Go live when you like.");
    assert_eq!(home.fix, "");
}

#[test]
fn live_shows_obs_figures_or_says_it_waits_for_them() {
    let mut view = off_air();
    let since = evening().timestamp() - 3802;
    view.state = json!({"type": "state", "obs": "connected", "live": true, "liveSince": since, "scene": "Gameplay", "mic": "on", "canUndo": false});
    // A check that isn't fine is said while live too, never "All fine" over it
    let muted = words::home(&view, evening());
    assert_eq!(muted.check_title, "Needs a look");
    assert_eq!(muted.check_summary, "Your mic is muted.");
    view.check.retain(|check| check.ok);
    let home = words::home(&view, evening());
    assert_eq!(
        home.headline,
        "Everything here comes from OBS as it happens."
    );
    assert_eq!(home.check_title, "Watching for problems");
    let labels: Vec<&str> = home.stats.iter().map(|s| s.label.as_str()).collect();
    assert_eq!(labels, ["On air", "Dropped frames", "Sending", "Mic Guard"]);
    assert_eq!(home.stats[0].value, "1:03:22");
    assert!(
        home.stats[0].sub.starts_with("Gameplay, since "),
        "{}",
        home.stats[0].sub
    );
    assert_eq!(
        home.stats[1].value, "…",
        "no figure is shown before OBS gives one"
    );
    view.stream = Some(StreamStats {
        kbps: 6012,
        dropped_percent: 1.5,
        cpu: 12.4,
        drawn_percent: 100.0,
        ..Default::default()
    });
    let home = words::home(&view, evening());
    assert_eq!(home.stats[1].value, "1.5%");
    assert_eq!(home.stats[1].tone, "warn");
    assert_eq!(home.stats[2].value, "6,012 kbps");
    assert_eq!(home.stats[2].tone, "ok");
}

/// Beta.10's hand test: "All fine" stood under "OBS is skipping frames".
#[test]
fn home_never_says_all_fine_over_a_figure_that_is_not() {
    let mut view = off_air();
    view.check.iter_mut().for_each(|check| check.ok = true);
    view.state = json!({"type": "state", "obs": "connected", "live": true, "scene": "Gameplay", "mic": "on"});
    let good = StreamStats {
        kbps: 6000,
        dropped_percent: 0.0,
        cpu: 12.0,
        drawn_percent: 100.0,
        ..Default::default()
    };
    view.stream = Some(good.clone());
    view.check = vec![check("live", true, "You're live.", "", "")];
    let home = words::home(&view, evening());
    assert!(home.check_summary.starts_with("All fine"));
    assert_eq!((home.check_done, home.check_total), (1, 1));
    assert_eq!(home.checks_left[0].words, "Nothing to fix");
    for (stream, says) in [
        (
            StreamStats {
                drawn_percent: 71.0,
                ..good.clone()
            },
            "skipping frames",
        ),
        (
            StreamStats {
                dropped_percent: 4.0,
                ..good.clone()
            },
            "Check your internet",
        ),
        (
            StreamStats {
                cpu: 91.0,
                ..good.clone()
            },
            "most of this PC",
        ),
    ] {
        view.stream = Some(stream);
        let home = words::home(&view, evening());
        assert_eq!(home.check_title, "Needs a look");
        assert!(home.check_summary.contains(says), "{}", home.check_summary);
        // Its own row and the count agree (tried with real skipped frames, 23 Dec): they
        // went on saying "Nothing to fix", 1 of 1, beside the warning
        let row = &home.checks_left[0];
        assert!(!row.ok && row.words != "Nothing to fix", "{}", row.words);
        assert_eq!((home.check_done, home.check_total), (0, 1));
    }
}

#[test]
fn a_deck_without_obs_keys_shows_no_obs_numbers_while_live() {
    let mut view = off_air();
    view.state = json!({"type": "state", "obs": "connected", "live": true, "scene": "Gameplay", "mic": "on", "canUndo": false});
    let mut settings = (*view.settings).clone();
    let profile = deck_app::templates::template("work")
        .unwrap()
        .pages(&deck_app::templates::Found::default());
    settings.profiles = vec![deck_core::deck::Profile::new("Work", profile)];
    view.settings = std::sync::Arc::new(settings);
    let home = words::home(&view, evening());
    assert!(
        home.stats.is_empty(),
        "OBS's numbers only on a deck that streams"
    );
}

#[test]
fn with_obs_closed_it_says_so_and_waits() {
    let mut view = off_air();
    view.obs = ObsView {
        words: "OBS is closed. Open OBS and the deck comes back by itself.".into(),
        ..ObsView::default()
    };
    view.state = json!({"type": "state", "obs": "closed", "text": "OBS is closed"});
    view.check = vec![check("obs", false, "OBS is closed.", "", "")];
    let home = words::home(&view, evening());
    assert_eq!(
        home.headline,
        "OBS is closed. Open OBS and the deck comes back by itself."
    );
    assert_eq!(home.check_title, "Waiting for OBS");
    assert_eq!(home.mic, "none");
    let side = words::side(&view);
    assert_eq!(
        (side.chip.as_str(), side.obs.as_str()),
        ("Off air", "OBS is closed")
    );
    assert_eq!((side.mic, side.last.as_str()), ("", "OBS is closed"));
    assert!(!side.obs_ok);
}

#[test]
fn a_deck_for_work_only_never_talks_about_obs() {
    let mut view = off_air();
    let mut settings = settings();
    settings.use_obs = false;
    view.settings = Arc::new(settings);
    view.obs = ObsView::default();
    let home = words::home(&view, evening());
    assert_eq!(home.headline, "Your deck is ready. It doesn't need OBS.");
    assert!(!home.uses_obs);
    let side = words::side(&view);
    assert_eq!(
        (side.chip.as_str(), side.obs.as_str()),
        ("Ready", "OBS isn't needed")
    );
    assert_eq!(side.last, "", "nothing about OBS in the bar either");
}

#[test]
fn the_sidebar_says_on_air_in_words_not_only_red() {
    let mut view = off_air();
    view.state["live"] = json!(true);
    let side = words::side(&view);
    assert_eq!((side.chip.as_str(), side.tone), ("On air", "live"));
    assert_eq!(side.obs, "OBS Studio connected");
    view.obs.practice = true;
    assert_eq!(words::side(&view).obs, "Practice OBS");
    assert!(words::mode(&view).starts_with("Practice: this is the stand-in OBS"));
}

#[test]
fn the_top_bar_says_the_mic_and_what_is_sent() {
    let mut view = off_air();
    let side = words::side(&view);
    assert_eq!((side.mic, side.mic_tone), ("Mic muted", "neutral"));
    assert_eq!(
        (side.last.as_str(), side.last_tone),
        ("OBS connected", "ok")
    );
    view.state["live"] = json!(true);
    // On air, a muted mic is worth a look; before OBS's first figures nothing is made up
    let side = words::side(&view);
    assert_eq!((side.mic, side.mic_tone), ("Mic muted", "warn"));
    assert_eq!(side.last, "");
    view.state["mic"] = json!("on");
    view.stream = Some(StreamStats {
        kbps: 6012,
        drawn_percent: 100.0,
        ..Default::default()
    });
    let side = words::side(&view);
    assert_eq!((side.mic, side.mic_tone), ("Mic on", "ok"));
    assert_eq!((side.last.as_str(), side.last_tone), ("Sent 100%", ""));
    // A healthy stream repeats nothing on the Deck page
    let home = words::home(&view, evening());
    assert!(words::needs_look(&home.stats).is_empty());
    view.stream.as_mut().unwrap().dropped_percent = 1.5;
    let side = words::side(&view);
    assert_eq!((side.last.as_str(), side.last_tone), ("Sent 98.5%", "warn"));
    let home = words::home(&view, evening());
    let look: Vec<&str> = words::needs_look(&home.stats)
        .iter()
        .map(|stat| stat.label.as_str())
        .collect();
    assert_eq!(look, ["Dropped frames"]);
}

#[test]
fn phones_online_first_and_at_most_three() {
    let mut view = off_air();
    let phone = |id: &str, connected: bool, seen: i64| PhoneView {
        id: id.into(),
        name: format!("Phone {id}"),
        connected,
        paired: 0,
        seen,
        health: None,
    };
    let now = evening().timestamp();
    view.phones = vec![
        phone("a", false, now - 7200),
        phone("b", true, now),
        phone("c", false, now - 60),
        phone("d", false, now - 86_400 * 3),
    ];
    let side = words::side(&view);
    assert_eq!(side.phones, "1 phone online");
    let home = words::home(&view, evening());
    let names: Vec<&str> = home.phones.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["Phone b", "Phone c", "Phone a"]);
    assert_eq!(home.phones[0].seen, "Online");
    assert_eq!(home.more_phones, "And 1 more on the Phones page");
    view.phones.clear();
    assert_eq!(words::side(&view).phones, "No phone paired");
}

#[test]
fn decks_say_how_many_keys_and_which_is_in_use() {
    let home = words::home(&off_air(), evening());
    assert_eq!(home.decks.len(), 2);
    assert_eq!(
        (
            home.decks[0].name.as_str(),
            home.decks[0].detail.as_str(),
            home.decks[0].in_use
        ),
        ("Streaming", "1 key", true)
    );
    assert_eq!(home.decks[1].detail, "0 keys");
}

#[test]
fn what_happened_shows_the_newest_six() {
    let mut view = off_air();
    let at = evening().timestamp();
    view.log = (0..8)
        .map(|n| LogEntry {
            at: at - n * 60,
            what: format!("Thing {n}"),
            who: String::new(),
            tone: "ok",
        })
        .collect();
    let home = words::home(&view, evening());
    assert_eq!(home.log.len(), 6);
    assert_eq!(home.log[0].what, "Thing 0");
    assert_eq!(home.log[0].time, "8:15 PM");
}

// Phones

#[test]
fn the_phones_screen_lists_every_phone_with_when_it_was_paired() {
    let mut view = off_air();
    let now = evening();
    let today = now.timestamp() - 3600;
    let earlier = Local
        .with_ymd_and_hms(2026, 11, 3, 12, 0, 0)
        .unwrap()
        .timestamp();
    view.phones = vec![
        PhoneView {
            id: "a".into(),
            name: "Old tablet".into(),
            connected: false,
            paired: earlier,
            seen: now.timestamp() - 300,
            health: None,
        },
        PhoneView {
            id: "b".into(),
            name: "Riya's phone".into(),
            connected: true,
            paired: today,
            seen: now.timestamp(),
            health: None,
        },
    ];
    let phones = words::phones(&view, now);
    let shown: Vec<(&str, &str, &str)> = phones
        .iter()
        .map(|p| (p.name.as_str(), p.status.as_str(), p.detail.as_str()))
        .collect();
    assert_eq!(
        shown,
        [
            ("Riya's phone", "Online", "Paired today"),
            ("Old tablet", "Seen 5 minutes ago", "Paired 3 Nov"),
        ]
    );
}

#[test]
fn the_pairing_panel_says_where_the_pc_is() {
    let mut view = off_air();
    view.link.port = 8780;
    view.link.addresses = vec!["192.168.1.23".into()];
    assert_eq!(words::pair_where(&view), "This PC: 192.168.1.23, port 8780");
    view.link.addresses.push("10.0.0.5".into());
    assert_eq!(
        words::pair_where(&view),
        "This PC: 192.168.1.23 or 10.0.0.5, port 8780"
    );
    view.link.addresses.clear();
    // On no network: a warning above the code says so, not a quiet line under it
    assert_eq!(words::pair_where(&view), "");
    assert!(words::pair_warning(&view).starts_with("This PC isn't on a home network"));
}

#[test]
fn the_six_digits_read_in_two_groups() {
    assert_eq!(words::code_words("482913"), "482 913");
    assert_eq!(words::code_words("12"), "12");
}

#[test]
fn the_qr_code_has_a_quiet_edge_and_holds_the_whole_link() {
    let link = "https://krez-control.netlify.app/pair#v=2&h=192.168.1.23&p=8780&f=2XfzN75yo3ORGp7Nag6gQ8i09wD9Q-BosPk4pAriBoU&t=r1e2feebj8RuszZeZC1qhQ&n=Streaming%20PC";
    let image = deck_app::ui::qr_image(link);
    let size = image.size();
    assert_eq!(size.width, size.height);
    // A version 7 or 8 code (45 or 49 modules) with four modules of edge on each side
    assert!((53..=57).contains(&size.width), "{size:?}");
}

// The Deck screen

fn key(label: &str, action: Action) -> Key {
    Key::new(label, action)
}

#[test]
fn a_scene_key_says_on_air_while_live_and_showing_off_air() {
    let mut view = off_air(); // OBS on Starting soon, off air
    let starting = key(
        "Starting",
        Action::new("scene", &[("name", "Starting soon")]),
    );
    let other = key("Gameplay", Action::new("scene", &[("name", "Gameplay")]));
    assert_eq!(words::key_state(&starting, &view), ("Showing".into(), "ok"));
    assert_eq!(words::key_state(&other, &view), (String::new(), "neutral"));
    view.state["live"] = json!(true);
    assert_eq!(
        words::key_state(&starting, &view),
        ("On air".into(), "live")
    );
}

/// Beta.10's hand test: Pause and Studio Mode were keys with no mark while they were on.
#[test]
fn pause_and_studio_mode_show_when_they_are_on() {
    let mut view = off_air();
    let pause = key("Pause", Action::new("record.pause.toggle", &[]));
    let record = key("Record", Action::new("record.toggle", &[]));
    let studio = key("Studio Mode", Action::new("studio.toggle", &[]));
    let quiet = (String::new(), "neutral");
    view.state["recording"] = json!(true);
    view.state["studio"] = json!(false);
    assert_eq!(words::key_state(&pause, &view), quiet);
    assert_eq!(words::key_state(&studio, &view), quiet);
    view.state["recordPaused"] = json!(true);
    view.state["studio"] = json!(true);
    assert_eq!(words::key_state(&pause, &view), ("Paused".into(), "live"));
    assert_eq!(
        words::key_state(&record, &view),
        ("Paused".into(), "neutral")
    );
    assert_eq!(words::key_state(&studio, &view), ("On".into(), "ok"));
}

#[test]
fn a_vertical_scene_key_says_on_air_from_the_vertical_stream() {
    let mut view = off_air();
    let short = key(
        "Shorts",
        Action::new("vertical.scene", &[("name", "Vertical cam")]),
    );
    assert_eq!(words::key_state(&short, &view), (String::new(), "neutral"));
    view.state["vertical"] = json!({"scene": "Vertical cam", "live": false});
    assert_eq!(words::key_state(&short, &view), ("Showing".into(), "ok"));
    view.state["vertical"]["live"] = json!(true);
    assert_eq!(words::key_state(&short, &view), ("On air".into(), "live"));
}

#[test]
fn a_mute_key_follows_what_obs_says_of_its_source() {
    let mut view = off_air(); // the desk mic is muted
    view.state["levels"] =
        json!([{"which": "desktop", "name": "Desktop Audio", "muted": false, "volume": 80}]);
    let mic = key("Mic", Action::new("mute.toggle", &[("source", "Desk mic")]));
    let desktop = key(
        "Desktop",
        Action::new("mute", &[("source", "Desktop Audio")]),
    );
    let camera = key("Cam", Action::new("mute", &[("source", "Webcam")]));
    assert_eq!(words::key_state(&mic, &view), ("Muted".into(), "live"));
    assert_eq!(words::key_state(&desktop, &view), ("On".into(), "ok"));
    assert_eq!(
        words::key_state(&camera, &view),
        (String::new(), "neutral"),
        "OBS doesn't report this one: nothing is guessed"
    );
}

#[test]
fn with_obs_closed_obs_keys_say_so_and_others_do_not() {
    let mut view = off_air();
    view.state = json!({"type": "state", "obs": "closed"});
    let scene = key("Gameplay", Action::new("scene", &[("name", "Gameplay")]));
    let media = key("Play", Action::new("media", &[("key", "play_pause")]));
    assert_eq!(
        words::key_state(&scene, &view),
        ("OBS is closed".into(), "off")
    );
    assert_eq!(words::key_state(&media, &view).1, "neutral");
}

#[test]
fn tiles_carry_the_icon_colour_and_folder_mark() {
    let view = off_air();
    let mut coloured = key("Clip", Action::new("replay.save", &[]));
    coloured.color = "teal".into();
    let folder = Key {
        body: deck_core::deck::Body::Folder(vec![Page::new("More", Vec::new())]),
        ..key("More", Action::new("replay.save", &[]))
    };
    let tiles = words::tiles(&[coloured, folder], &view);
    assert_eq!(tiles[0].color, Some((0x4F, 0xD8, 0xC8)), "mint");
    assert!(tiles[0].icon.starts_with('M'));
    assert!(tiles[1].folder);
    assert_eq!(tiles[1].state, "Folder");
    assert_eq!(
        words::key_colour("red"),
        None,
        "red and green mean states, never colours"
    );
}

#[test]
fn fields_offer_obs_names_and_keep_one_obs_does_not_list() {
    let mut view = off_air();
    view.names.scenes = vec!["Starting soon".into(), "Gameplay".into()];
    let action = Action::new("scene", &[("name", "Old scene")]);
    let fields = words::fields(&action, &view);
    let names: Vec<&str> = fields.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["name", "transition"], "OBS's own id is never shown");
    assert_eq!(fields[0].kind, "choice");
    assert_eq!(
        fields[0].choices,
        ["Old scene", "Starting soon", "Gameplay"]
    );
    assert!(fields[0].required);
    assert_eq!(fields[1].kind, "switch");
    view.names.scenes.clear();
    assert_eq!(
        words::fields(&action, &view)[0].hint,
        "Open OBS to pick from its scenes"
    );
}

#[test]
fn a_paused_mic_guard_says_when_it_comes_back() {
    let mut view = off_air();
    let mut settings = (*view.settings).clone();
    settings.mic_guard.on = true;
    view.settings = Arc::new(settings);
    let until = chrono::Utc::now().timestamp() + 600;
    view.state = json!({"type": "state", "obs": "connected", "live": true, "scene": "Gameplay", "mic": "on", "guardPausedUntil": until});
    let home = words::home(&view, evening());
    let guard = home.stats.iter().find(|s| s.label == "Mic Guard").unwrap();
    assert_eq!(guard.value, "Paused");
    assert!(
        guard.sub.starts_with("Back on by itself at "),
        "{}",
        guard.sub
    );
    assert_eq!(guard.tone, "warn");

    // Past its time: watching again, without waiting for OBS
    view.state["guardPausedUntil"] = json!(until - 1200);
    let home = words::home(&view, evening());
    let guard = home.stats.iter().find(|s| s.label == "Mic Guard").unwrap();
    assert_eq!(guard.value, "Watching");
}

#[test]
fn the_countdown_reads_both_ways() {
    assert_eq!(words::countdown_words(0), "Off");
    assert_eq!(words::countdown_words(5), "5 seconds");
    assert_eq!(words::countdown_seconds("10 seconds"), 10);
    assert_eq!(words::countdown_seconds("Off"), 0);
    assert_eq!(
        words::countdown_seconds("7 seconds"),
        0,
        "only the listed choices"
    );
}

#[test]
fn effects_follow_the_choice_and_on_auto_the_pc() {
    assert!(words::effects_light("light", false));
    assert!(!words::effects_light("full", true));
    assert!(words::effects_light("auto", true));
    assert!(!words::effects_light("auto", false));
    for choice in ["auto", "full", "light"] {
        assert_eq!(words::effects_choice(words::effects_words(choice)), choice);
    }
    assert!(words::effects_note("auto", true).contains("Balanced picked Saver"));
    assert!(words::effects_note("auto", false).contains("Balanced picked Best look"));
}

#[test]
fn a_phone_job_is_checked_against_obs_and_the_desk_signs() {
    use deck_core::deck::PhoneJob;
    let mut view = off_air();
    assert_eq!(
        words::phone_job(&view, "deck", ""),
        Ok(Some(PhoneJob::Deck))
    );
    assert!(
        words::phone_job(&view, "chat", "").is_err(),
        "no chat name yet: the chat would be empty"
    );
    let mut with_chat = (*view.settings).clone();
    with_chat.chat_twitch = "someone".into();
    view.settings = Arc::new(with_chat);
    assert_eq!(
        words::phone_job(&view, "chat", ""),
        Ok(Some(PhoneJob::Chat))
    );
    assert!(
        words::phone_job(&view, "tally", "").is_err(),
        "no scene from OBS yet: never a guess"
    );
    view.names.scenes = vec!["Gameplay".into(), "BRB".into()];
    assert_eq!(
        words::phone_job(&view, "tally", ""),
        Ok(Some(PhoneJob::Tally("Gameplay".into())))
    );
    assert!(words::phone_job(&view, "tally", "Nope").is_err());
    assert_eq!(
        words::phone_job(&view, "sign", "Back soon"),
        Ok(Some(PhoneJob::Sign("Back soon".into())))
    );
    assert!(words::phone_job(&view, "sign", "Anything").is_err());
    assert!(words::phone_job(&view, "run", "cmd").is_err());
    assert_eq!(
        words::phone_job(&view, "clock", ""),
        Ok(Some(PhoneJob::Clock))
    );
    assert_eq!(
        words::phone_job(&view, "helper", ""),
        Ok(Some(PhoneJob::Helper))
    );
    assert_eq!(
        words::phone_job(&view, "talk", ""),
        Ok(Some(PhoneJob::Talk))
    );
    for job in [PhoneJob::Clock, PhoneJob::Helper, PhoneJob::Talk] {
        assert_eq!(PhoneJob::from_json(&job.to_json()), Some(job));
    }

    let mut settings = (*view.settings).clone();
    settings
        .phone_jobs
        .insert("a".into(), PhoneJob::Tally("BRB".into()));
    view.settings = Arc::new(settings);
    view.phones = vec![PhoneView {
        id: "a".into(),
        name: "Asus".into(),
        connected: true,
        paired: 0,
        seen: 0,
        health: None,
    }];
    let listed = &words::phones(&view, evening())[0];
    assert_eq!(
        (listed.job.as_str(), listed.job_part.as_str()),
        ("tally", "BRB")
    );
}

// After the stream

/// A show that was vertical only, horizontal only, or both (owner, 17 Dec): a chapter
/// list for each stream it had, and Home's last stream a bar for each.
#[test]
fn each_stream_of_a_show_gets_its_own_chapters_and_bar() {
    use deck_core::recap::Recap;
    let now = Local.with_ymd_and_hms(2026, 12, 4, 23, 50, 0).unwrap();
    let started = Local
        .with_ymd_and_hms(2026, 12, 4, 21, 0, 0)
        .unwrap()
        .timestamp();

    // Vertical only: no horizontal list, the vertical one is "Your vertical stream"
    let mut vertical = Recap::new(started);
    vertical.vertical_scene(started, started, "V: Starting");
    vertical.vertical_scene(started + 120, started, "V: Game");
    vertical.mark(started + 600, "Mark key");
    vertical.vertical_scene(started + 900, started, "V: Game 2");
    vertical.vertical_scene(started + 903, started, "V: Game");
    vertical.ended = Some(started + 1800);
    let view = View {
        recaps: vec![vertical],
        ..View::default()
    };
    let after = words::after(&view, 0, now);
    assert_eq!(after.groups.len(), 1);
    assert_eq!(after.groups[0].title, "Your vertical stream");
    assert!(after.groups[0].vertical);
    assert_eq!(
        after.groups[0].chapters,
        "00:00 V: Starting\n02:00 V: Game\n10:00 Mark 1\n15:00 V: Game 2"
    );
    assert_eq!(
        after.groups[0].left_out,
        "1 quick scene change (under 10 seconds) isn't a chapter."
    );
    assert_eq!(after.streams, ["Today, 9:00 PM · 30:00 · Vertical"]);
    let home = words::home(&view, now);
    assert_eq!(home.stretch_label, "Vertical");
    assert_eq!(
        home.stretches
            .iter()
            .map(|s| s.scene.as_str())
            .collect::<Vec<_>>(),
        ["V: Starting", "V: Game", "V: Game 2", "V: Game"]
    );
    assert!(home.vertical_stretches.is_empty());

    // Both at once: two lists and two bars, each timed from its own start
    let mut both = Recap::new(started);
    both.main_live(started);
    both.scene(started, "Starting soon");
    both.scene(started + 300, "Gameplay");
    both.vertical_scene(started + 60, started + 60, "V: Talk");
    both.mark(started + 600, "Mark key");
    both.ended = Some(started + 3600);
    let view = View {
        recaps: vec![both],
        ..View::default()
    };
    let after = words::after(&view, 0, now);
    let titles: Vec<&str> = after.groups.iter().map(|g| g.title.as_str()).collect();
    assert_eq!(titles, ["Horizontal stream", "Vertical stream"]);
    assert_eq!(
        after.groups[0].chapters,
        "00:00 Starting soon\n05:00 Gameplay\n10:00 Mark 1"
    );
    assert_eq!(after.groups[1].chapters, "00:00 V: Talk\n09:00 Mark 1");
    let home = words::home(&view, now);
    assert_eq!(home.stretch_label, "Horizontal");
    assert_eq!(home.vertical_stretches[0].scene, "V: Talk");
}

#[test]
fn after_the_stream_says_what_a_stream_kept() {
    use deck_core::recap::Recap;
    let now = Local.with_ymd_and_hms(2026, 12, 4, 23, 50, 0).unwrap();
    let started = Local
        .with_ymd_and_hms(2026, 12, 4, 21, 30, 0)
        .unwrap()
        .timestamp();
    let mut recap = Recap::new(started);
    recap.mark(started + 492, "Mark key");
    recap.mark(started + 1900, "Mark key");
    recap.clip(started + 1912, "C:/Videos/Replay 1.mkv");
    recap.ended = Some(started + 8048);
    let mut older = Recap::new(started - 86_400);
    older.ended = Some(started - 80_000);
    let view = View {
        recaps: vec![recap, older],
        ..View::default()
    };

    let after = words::after(&view, 0, now);
    assert!(!after.empty && !after.live);
    assert_eq!(
        after.title,
        "After the stream: Today, 9:30 PM to 11:44 PM · kept on this PC only"
    );
    assert_eq!(
        after.chips,
        [
            "Was live 2:14:08",
            "2 marks",
            "1 clip",
            "No Mic Guard catches"
        ]
    );
    assert_eq!(after.groups.len(), 1, "one stream, one list");
    assert_eq!(after.groups[0].title, "Your stream");
    assert_eq!(
        after.groups[0].chapters,
        "00:00 Intro\n08:12 Mark 1\n31:40 Mark 2"
    );
    assert!(after.groups[0].notes.is_empty());
    assert_eq!(
        after.groups[0].left_out, "",
        "nothing left out: no second list"
    );
    assert_eq!(after.clips[0].name, "Replay 1");
    assert!(after.clips[0].file);
    assert_eq!(
        after.streams,
        ["Today, 9:30 PM · 2:14:08", "Yesterday, 9:30 PM · 1:46:40"]
    );

    let home = words::home(&view, now);
    assert_eq!(home.last_stream, "9:30 PM · 2:14:08 · 1 clip, 2 marks");

    let older = words::after(&view, 1, now);
    assert_eq!(older.chosen, 1);
    assert_eq!(older.chips[1], "0 marks");
    assert!(older.groups[0].notes[0].starts_with("YouTube needs 3 chapters"));

    assert!(words::after(&View::default(), 0, now).empty);
    assert_eq!(words::home(&View::default(), now).last_stream, "");

    // A stream still running is not a last stream: Home shows the one before it
    let mut running = view.clone();
    let mut live = running.recaps[0].clone();
    live.ended = None;
    running.recaps.insert(0, live);
    assert_eq!(
        words::home(&running, now).last_stream,
        "9:30 PM · 2:14:08 · 1 clip, 2 marks"
    );
}

#[test]
fn a_stream_still_live_is_this_stream() {
    use deck_core::recap::Recap;
    let now = Local.with_ymd_and_hms(2026, 12, 4, 23, 50, 0).unwrap();
    let started = Local
        .with_ymd_and_hms(2026, 12, 4, 21, 30, 0)
        .unwrap()
        .timestamp();
    let view = View {
        recaps: vec![Recap::new(started)],
        ..View::default()
    };
    let after = words::after(&view, 0, now);
    assert!(after.live);
    assert_eq!(
        after.title,
        "This stream: Today, 9:30 PM, live now · kept on this PC only"
    );
}

#[test]
fn closing_the_window_choices_go_both_ways() {
    for choice in ["ask", "tray", "quit"] {
        assert_eq!(words::close_choice(words::close_words(choice)), choice);
    }
    assert_eq!(words::close_choice("Something else"), "ask");
}

#[test]
fn a_phones_own_news_shows_as_chips_and_a_low_battery_warns() {
    use deck_app::view::PhoneHealth;
    let mut view = off_air();
    view.phones = vec![PhoneView {
        id: "a".into(),
        name: "Asus".into(),
        connected: true,
        paired: 0,
        seen: 0,
        health: Some(PhoneHealth {
            battery: Some(18),
            charging: false,
            network: "wifi".into(),
            android: "14".into(),
            app: "0.57.0".into(),
            effects: "Auto".into(),
            light: true,
            answers_ms: Some(28),
        }),
    }];
    let phone = words::phones(&view, evening())[0].clone();
    assert_eq!(phone.network, "Wi-Fi, same network");
    assert_eq!(phone.battery, "Battery 18%");
    assert!(phone.battery_low);
    assert_eq!(phone.answers, "Answers in 28 ms right now");
    assert_eq!(phone.meta, "Android 14 · app 0.57.0");
    assert!(phone.warn.starts_with("Battery is low"));
    assert_eq!(phone.effects_note, "Balanced is saving on this slow phone.");
    view.phones[0].health.as_mut().unwrap().charging = true;
    let phone = words::phones(&view, evening())[0].clone();
    assert_eq!(
        (phone.battery.as_str(), phone.warn.as_str()),
        ("Charging, 18%", "")
    );
}

#[test]
fn first_runs_try_it_names_a_key_and_says_only_what_the_pc_answered() {
    let keys = vec![Key::new(
        "Gameplay",
        Action::new("scene", &[("name", "Gameplay")]),
    )];
    let mut view = View {
        settings: Arc::new(Settings {
            profiles: vec![Profile::new("Streaming", vec![Page::new("Main", keys)])],
            ..Settings::default()
        }),
        ..View::default()
    };
    assert_eq!(
        words::first_tap_words(&view),
        (
            "Waiting for your tap".to_string(),
            "Tap Gameplay on your phone and watch it happen.".to_string()
        )
    );
    view.first_tap = Some(deck_app::view::FirstTap {
        key: "Gameplay".into(),
        ok: false,
        words: "OBS is closed".into(),
        answers_ms: Some(28),
    });
    assert_eq!(
        words::first_tap_words(&view).1,
        "Gameplay didn't run: OBS is closed. Fix that and tap again, or finish now."
    );
    view.first_tap = Some(deck_app::view::FirstTap {
        key: "Gameplay".into(),
        ok: true,
        words: String::new(),
        answers_ms: Some(28),
    });
    assert_eq!(
        words::first_tap_words(&view),
        (
            "It worked".to_string(),
            "Gameplay ran. The phone answers in 28 ms.".to_string()
        )
    );
}

#[test]
fn homes_last_stream_card_shows_its_scenes_moments_and_counts() {
    use deck_core::recap::Recap;
    let now = Local.with_ymd_and_hms(2026, 12, 4, 23, 50, 0).unwrap();
    let started = Local
        .with_ymd_and_hms(2026, 12, 4, 21, 30, 0)
        .unwrap()
        .timestamp();
    let mut recap = Recap::new(started);
    recap.scene(started, "Starting soon");
    recap.scene(started + 300, "Gameplay");
    recap.mark(started + 1000, "Mark key");
    recap.catch(started + 2500, "Talking while muted");
    recap.ended = Some(started + 5000);
    let view = View {
        recaps: vec![recap],
        ..View::default()
    };
    let home = words::home(&view, now);
    assert_eq!(home.last_when, "9:30 PM · 1 h 23 min");
    let stretches: Vec<(&str, u32, &str)> = home
        .stretches
        .iter()
        .map(|s| (s.scene.as_str(), s.share, s.length.as_str()))
        .collect();
    assert_eq!(
        stretches,
        [
            ("Starting soon", 60, "5 min"),
            ("Gameplay", 940, "1 h 18 min")
        ]
    );
    let ticks: Vec<(u32, &str)> = home.ticks.iter().map(|t| (t.at, t.kind.as_str())).collect();
    assert_eq!(ticks, [(200, "mark"), (500, "catch")]);
    assert_eq!(
        home.last_counts,
        ["1 mark", "1 Mic Guard catch"],
        "no count of nothing"
    );
    assert!(
        !home.last_stream.contains("0 clips"),
        "{}",
        home.last_stream
    );
}

#[test]
fn an_app_key_offers_the_start_menu_and_shows_its_scene_only_when_switching() {
    use deck_app::words::{fields, APP_PICK};
    use deck_core::laptop::InstalledApp;
    let mut view = deck_app::view::View::default();
    let open = Action::new("app", &[("path", r"C:\Apps\Spotify.exe")]);
    let names: Vec<String> = fields(&open, &view).into_iter().map(|f| f.name).collect();
    assert_eq!(names, ["path", "mode"], "no list yet, no scene");
    view.apps = vec![InstalledApp {
        name: "Spotify".into(),
        path: r"C:\Start\Spotify.lnk".into(),
    }];
    let shown = fields(&open, &view);
    assert_eq!(shown[0].name, APP_PICK);
    assert_eq!(shown[0].choices, ["Spotify"]);
    let mode = shown.iter().find(|f| f.name == "mode").unwrap();
    assert_eq!(mode.value, "Open it");
    let switching = Action::new(
        "app",
        &[
            ("path", "x.lnk"),
            ("mode", "scene"),
            ("program", "x.exe"),
            ("scene", "Gameplay"),
        ],
    );
    let names: Vec<String> = fields(&switching, &view)
        .into_iter()
        .map(|f| f.name)
        .collect();
    assert_eq!(
        names,
        [APP_PICK, "path", "mode", "scene"],
        "the program stays hidden"
    );
}

#[test]
fn the_rings_say_what_obs_counted() {
    let rings = words::stream_rings(&StreamStats {
        kbps: 6000,
        dropped_percent: 1.5,
        cpu: 12.4,
        drawn_percent: 99.96,
        ..Default::default()
    });
    let said: Vec<_> = rings
        .iter()
        .map(|r| (r.label.as_str(), r.value.as_str(), r.part))
        .collect();
    assert_eq!(
        said,
        [
            ("Frames sent", "98.5%", 99),
            ("Frames drawn", "100.0%", 100),
            ("OBS's CPU", "12%", 12)
        ]
    );
}

/// Plan 6.68 (owner, 12 Dec): each stream's figures apart. OBS's are the horizontal
/// stream's; the vertical plugin shares none, and its line says so instead of a number
#[test]
fn both_streams_live_show_each_streams_own_line() {
    let mut view = off_air();
    let since = evening().timestamp() - 60;
    view.state = json!({"type": "state", "obs": "connected", "live": true, "liveAny": true, "liveSince": since, "scene": "Gameplay", "mic": "on", "canUndo": false,
        "vertical": {"scene": "V: Cam", "live": true, "liveSince": since, "recording": false, "backtrack": false}});
    view.stream = Some(StreamStats {
        kbps: 6000,
        dropped_percent: 0.2,
        cpu: 10.0,
        drawn_percent: 100.0,
        ..Default::default()
    });
    let home = words::home(&view, evening());
    let labels: Vec<&str> = home.stats.iter().map(|s| s.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "On air",
            "Dropped frames",
            "Sending",
            "Vertical stream",
            "Mic Guard"
        ]
    );
    assert_eq!(home.stats[1].sub, "From OBS, horizontal stream");
    assert_eq!(home.stats[3].value, "On air");

    // Only the vertical stream: no OBS figures waiting for ever
    view.state["live"] = json!(false);
    view.stream = None;
    let home = words::home(&view, evening());
    let labels: Vec<&str> = home.stats.iter().map(|s| s.label.as_str()).collect();
    assert_eq!(labels, ["On air", "Vertical stream", "Mic Guard"]);
}

#[test]
fn a_dashes_label_is_a_divider_and_a_long_label_shrinks() {
    use deck_app::words::{is_divider, is_long};
    assert!(is_divider("------"));
    assert!(is_divider(" — — "));
    assert!(!is_divider("-"));
    assert!(!is_divider("Go - live"));
    assert!(!is_divider(""));
    assert!(is_long("Start the countdown timer"));
    assert!(!is_long("Go live"));
}

#[test]
fn home_and_phones_share_one_battery_rule() {
    use deck_app::view::PhoneHealth;
    let phone = |battery: u8, charging: bool| PhoneView {
        id: format!("{battery}{charging}"),
        name: "Asus".into(),
        connected: true,
        paired: 0,
        seen: 0,
        health: Some(PhoneHealth {
            battery: Some(battery),
            charging,
            ..PhoneHealth::default()
        }),
    };
    for (battery, charging) in [
        (18, false),
        (18, true),
        (19, false),
        (20, false),
        (76, false),
    ] {
        let mut view = off_air();
        view.phones = vec![phone(battery, charging)];
        let home = words::home(&view, evening()).phones[0].low;
        let page = words::phones(&view, evening())[0].battery_low;
        assert_eq!(home, page, "{battery}%, charging {charging}");
        assert_eq!(home, battery < words::LOW_PHONE_BATTERY && !charging);
    }
}

/// Plan 6.99: in each state, no line on Home says the opposite of another.
#[test]
fn home_never_contradicts_itself() {
    // Off air with two things to check: the count is said once, the same way
    let mut view = off_air();
    view.check[3] = check(
        "replay",
        false,
        "The replay buffer is off.",
        "replay",
        "Turn on",
    );
    view.check.push(check(
        "disk",
        true,
        "50 GB free for recordings and clips.",
        "",
        "",
    ));
    let home = words::home(&view, evening());
    assert_eq!(
        home.headline,
        "Off air. 2 things to check before you go live."
    );
    assert!(
        !home.headline.contains("Good to go"),
        "ready and not ready at once"
    );
    let labels: Vec<&str> = home
        .checks_left
        .iter()
        .chain(&home.checks_right)
        .map(|c| c.label.as_str())
        .collect();
    assert!(labels.contains(&"Disk space"), "{labels:?}");
    assert!(
        !labels.contains(&"Check"),
        "every line names what it checks"
    );

    // Live: "live" is said by the card's title, not again by the headline and the check
    let mut view = off_air();
    view.state = json!({"type": "state", "obs": "connected", "live": true, "scene": "Gameplay", "mic": "on", "canUndo": false});
    view.check = vec![check("live", true, "You're live.", "", "")];
    let home = words::home(&view, evening());
    let lines = [
        home.headline.as_str(),
        home.check_title.as_str(),
        home.check_summary.as_str(),
        home.checks_left[0].label.as_str(),
        home.checks_left[0].words.as_str(),
    ];
    for line in lines {
        assert!(
            !line.to_lowercase().contains("live"),
            "{line:?} says live again"
        );
    }

    // OBS closed: the check waits, and no line says OBS is connected or live
    let mut view = off_air();
    view.obs.connected = false;
    view.obs.words = "OBS is closed. Open OBS and the deck comes back by itself.".into();
    let home = words::home(&view, evening());
    assert_eq!(home.check_title, "Waiting for OBS");
    assert!(!home.obs_connected && !home.live);
    assert!(home.stats.is_empty() && home.rings.is_empty());
}

#[test]
fn the_giveaway_page_says_what_to_fix_who_entered_and_who_won() {
    use deck_core::chat::Line;
    use deck_core::giveaway::Giveaway;
    let line = |name: &str, text: &str| Line {
        name: name.into(),
        text: text.into(),
        color: String::new(),
        platform: "twitch".into(),
        paid: false,
    };
    let now = Local.with_ymd_and_hms(2026, 12, 18, 20, 0, 0).unwrap();
    let at = now.timestamp();

    // None yet, and no channel: the page says what to add first
    let none = words::giveaway(&View::default(), "", now);
    assert!(!none.open);
    assert_eq!(none.fix, "channel");
    assert_eq!(none.draw_note, "Start a giveaway first");
    assert_eq!(none.minutes, "2 minutes");
    assert!(none.announcement.contains("!join"));

    // Open with three in, one drawn, who has answered since
    let settings = Settings {
        chat_twitch: "krez".into(),
        ..Settings::default()
    };
    let mut open = Giveaway::start("!join", 5, &[], at - 60);
    for name in ["ana", "ben", "cara"] {
        open.hear(&line(name, "!join"), &[], at - 50);
    }
    open.draw_with(&[], 1, at - 20);
    let winner = open.winners[0].entry.name.clone();
    open.hear(&line(&winner, "hi, it's me"), &[], at - 10);
    let mut past = Giveaway::start("!win", 0, &[], at - 86_400);
    past.hear(&line("dee", "!win"), &[], at - 86_000);
    past.end(at - 85_000);
    let view = View {
        settings: Arc::new(settings),
        giveaways: vec![open, past],
        ..View::default()
    };
    let page = words::giveaway(&view, "", now);
    assert!(page.open);
    assert_eq!(page.count_words, "3 entries");
    assert_eq!(page.left, "4:00 left");
    assert_eq!(
        page.fix, "phone",
        "chat comes through a phone, and none is in"
    );
    assert_eq!(page.entries[0].0, "cara", "newest first");
    assert_eq!(page.entries[0].1, "Twitch");
    assert_eq!(page.winner, winner);
    assert_eq!(page.winner_of, "1 of 3 entries");
    assert_eq!(
        page.winner_answer,
        "Answered 10 seconds after the draw: hi, it's me"
    );
    assert!(page.can_draw, "two names are left to draw");
    assert_eq!(page.past.len(), 1);
    assert_eq!(page.past[0].1, "!win");
    assert_eq!(page.past[0].2, "1 entry");
    assert!(
        page.never.iter().any(|n| n == "krez"),
        "your own channel never wins"
    );

    // The search narrows the list
    let found = words::giveaway(&view, "BE", now);
    assert_eq!(found.entries.len(), 1);
    assert_eq!(found.entries[0].0, "ben");
}
