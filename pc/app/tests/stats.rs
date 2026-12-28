//! Stats (final design): every figure is what OBS said, a dip is named only when the
//! speed fell, and the tip follows the figures.

use chrono::{Local, TimeZone};
use deck_app::stats::stats;
use deck_app::view::{ObsStats, StreamStats, View};
use serde_json::json;

const START: i64 = 1_800_000_000;

fn obs() -> ObsStats {
    ObsStats {
        fps: 60.0,
        fps_set: 60.0,
        missed: 0,
        drawn: 100_000,
        skipped: 0,
        encoded: 100_000,
        cpu: 18.0,
        memory_mb: 900.0,
        disk_free_mb: Some(212.0 * 1024.0),
    }
}

fn live() -> View {
    let mut view = View::default();
    view.obs.connected = true;
    view.state = json!({"type": "state", "obs": "connected", "live": true});
    view.stream = Some(StreamStats {
        kbps: 5993,
        dropped: 14,
        sent: 223_140,
        ..Default::default()
    });
    view.obs_stats = Some(obs());
    view.speeds = (0..60).map(|n| (START + n * 2, 6000)).collect();
    view
}

fn label<'a>(words: &'a deck_app::stats::StatsWords, name: &str) -> &'a deck_app::words::StatWords {
    words.cards.iter().find(|card| card.label == name).unwrap()
}

#[test]
fn a_healthy_stream_shows_obs_figures_and_says_nothing_needs_changing() {
    let now = Local.timestamp_opt(START + 120, 0).unwrap();
    let words = stats(&live(), now);
    let labels: Vec<&str> = words.cards.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Frames per second",
            "Bitrate",
            "Dropped frames",
            "Missed by OBS",
            "Skipped by encoder"
        ]
    );
    assert_eq!(label(&words, "Frames per second").sub, "Of 60, steady");
    assert_eq!(label(&words, "Bitrate").value, "5,993 kbps");
    assert_eq!(label(&words, "Bitrate").sub, "Usually 6,000");
    assert_eq!(label(&words, "Dropped frames").value, "0.01%");
    assert_eq!(
        label(&words, "Dropped frames").sub,
        "14 of 223,140, network"
    );
    assert!(
        words.cards.iter().all(|card| card.tone == "ok"),
        "{:?}",
        words.cards
    );
    assert!(words.chart.starts_with("M0.0 "), "{}", words.chart);
    assert_eq!(
        words.chart_top, "6,500 kbps",
        "the top line is a round number"
    );
    assert!(!words.usual.is_empty());
    assert!(words.dip.is_empty(), "a steady stream has no dip");
    assert_eq!(words.tip_tone, "ok");
    let pc: Vec<(&str, &str)> = words
        .pc
        .iter()
        .map(|row| (row.label.as_str(), row.value.as_str()))
        .collect();
    assert_eq!(
        pc,
        [
            ("OBS's processor use", "18%"),
            ("OBS's memory", "900 MB"),
            ("Free space for recordings", "212 GB")
        ]
    );
    assert!(words.report.contains("Bitrate: 5,993 kbps (Usually 6,000)"));
}

#[test]
fn a_fall_in_speed_is_marked_with_when_and_how_long() {
    let mut view = live();
    // 40 seconds at a tenth of the usual, from the 20th reading
    for (at, kbps) in view.speeds.iter_mut().skip(20).take(20) {
        let _ = at;
        *kbps = 600;
    }
    let now = Local.timestamp_opt(START + 120, 0).unwrap();
    let words = stats(&view, now);
    let began = Local.timestamp_opt(START + 40, 0).unwrap();
    assert_eq!(
        words.dip,
        format!("{}: the bitrate fell for 40 s", began.format("%-I:%M %p"))
    );
    assert!(words.report.contains("the bitrate fell"));
}

#[test]
fn the_tip_names_the_first_thing_the_figures_show() {
    let now = Local.timestamp_opt(START + 120, 0).unwrap();
    let mut view = live();
    view.obs_stats = Some(ObsStats {
        skipped: 500,
        ..obs()
    });
    let words = stats(&view, now);
    assert_eq!(label(&words, "Skipped by encoder").tone, "warn");
    assert!(words.tip.contains("encoder"), "{}", words.tip);

    view.stream = Some(StreamStats {
        kbps: 5000,
        dropped: 5000,
        sent: 100_000,
        ..Default::default()
    });
    let words = stats(&view, now);
    assert_eq!(label(&words, "Dropped frames").tone, "warn");
    assert!(words.tip.contains("lost on the way out"), "{}", words.tip);

    view.obs_stats = Some(ObsStats { fps: 41.0, ..obs() });
    view.stream = live().stream;
    let words = stats(&view, now);
    assert_eq!(
        label(&words, "Frames per second").sub,
        "Of 60, falling behind"
    );
    assert!(words.tip.contains("draw every frame"), "{}", words.tip);
}

#[test]
fn off_air_and_with_obs_closed_nothing_is_guessed() {
    let now = Local.timestamp_opt(START, 0).unwrap();
    let mut view = live();
    view.state = json!({"type": "state", "obs": "connected", "live": false});
    view.speeds.clear();
    let words = stats(&view, now);
    assert_eq!(label(&words, "Bitrate").value, "–");
    assert_eq!(label(&words, "Bitrate").sub, "Shows while live");
    assert_eq!(label(&words, "Dropped frames").value, "–");
    assert_eq!(
        label(&words, "Frames per second").value,
        "60",
        "OBS's own figures stay"
    );
    assert!(words.chart.is_empty());
    assert!(words.note.starts_with("Off air"));

    view.obs.connected = false;
    view.obs_stats = None;
    let words = stats(&view, now);
    assert!(words.cards.iter().all(|card| card.value == "–"));
    assert!(words.pc.is_empty());
    assert!(words.note.starts_with("OBS is closed"));
    assert_eq!(words.tip, "Open OBS to see its figures.");
}

// Editing, Meetings and This PC: the whole PC as Windows reports it

use deck_app::stats::{opens_on, pc_tab};
use deck_system::load::Load;

fn busy_pc() -> View {
    let mut view = View::default();
    view.obs.connected = true;
    view.pc_load = Some(Load {
        cpu: Some(42.0),
        gpu: Some(78.0),
        memory_used_mb: 14.1 * 1024.0,
        memory_total_mb: 16.0 * 1024.0,
        free_mb: Some(38.0 * 1024.0),
    });
    view.loads = (0..30)
        .map(|n| (START + n * 2, Some(30.0 + n as f64), Some(60.0)))
        .collect();
    view
}

#[test]
fn it_opens_on_what_you_are_doing_now() {
    let mut view = View::default();
    assert_eq!(opens_on(&view), 0, "nothing going on: Streaming");
    let mut without = (*view.settings).clone();
    without.use_obs = false;
    let no_stream = View {
        settings: std::sync::Arc::new(without),
        ..View::default()
    };
    assert_eq!(opens_on(&no_stream), 3, "doesn't stream: This PC");
    let words = stats(&no_stream, chrono::Local::now());
    assert!(words.note.starts_with("Streaming is off"), "{}", words.note);
    assert_eq!(label(&words, "Frames per second").sub, "Streaming is off");
    assert!(
        pc_tab(&no_stream, 3, chrono::Local::now()).side.is_empty(),
        "nothing about OBS"
    );
    view.open_apps = vec!["chrome.exe".into(), "msedge.exe".into()];
    assert_eq!(opens_on(&view), 0, "a web browser open isn't a call");
    view.open_apps.push("zoom.exe".into());
    assert_eq!(opens_on(&view), 2, "a call app open: Meetings");
    let words = pc_tab(&view, 2, chrono::Local::now());
    assert_eq!(words.line, "Zoom is open", "not Chrome");
    view.open_apps.push("Resolve.exe".into());
    assert_eq!(opens_on(&view), 1, "an editing app open: Editing");
    view.state = json!({"live": true});
    assert_eq!(opens_on(&view), 0, "live: Streaming, whatever else is open");
}

#[test]
fn editing_shows_the_pcs_own_figures_and_nothing_an_editor_never_shares() {
    let now = Local.timestamp_opt(START + 60, 0).unwrap();
    let mut view = busy_pc();
    view.open_apps = vec!["resolve.exe".into()];
    let words = pc_tab(&view, 1, now);
    assert_eq!(words.line, "DaVinci Resolve is open");
    let labels: Vec<&str> = words.cards.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(
        labels,
        ["Processor", "Graphics card", "Memory", "Free space"]
    );
    assert_eq!(words.cards[0].value, "42%");
    assert_eq!(words.cards[2].value, "14.1 GB");
    assert_eq!(words.cards[2].sub, "Of 16 GB, nearly full");
    assert_eq!(words.cards[2].tone, "warn", "88% of memory is nearly full");
    assert_eq!(words.cards[3].value, "38 GB");
    assert!(
        words.side.is_empty() && !words.report.contains("Not shared"),
        "what an editor never shares isn't shown"
    );
    assert!(
        words.tip.starts_with("Memory is nearly full"),
        "{}",
        words.tip
    );
    assert!(words.cpu_chart.starts_with("M0.0 "));
    assert!(words.gpu_chart.starts_with("M0.0 "));
    // In front, it says so
    view.front_app = "resolve.exe".into();
    assert_eq!(pc_tab(&view, 1, now).line, "DaVinci Resolve is in front");
    assert!(pc_tab(&view, 1, now).report.contains("Editing"));
}

#[test]
fn low_space_turns_amber_below_20_gb() {
    let now = Local.timestamp_opt(START + 60, 0).unwrap();
    let mut view = busy_pc();
    if let Some(load) = view.pc_load.as_mut() {
        load.memory_used_mb = 4.0 * 1024.0;
        load.free_mb = Some(12.0 * 1024.0);
    }
    let words = pc_tab(&view, 1, now);
    assert_eq!(words.cards[3].tone, "warn");
    assert!(
        words.tip.starts_with("Space is running low"),
        "{}",
        words.tip
    );
}

#[test]
fn meetings_shows_windows_mic_and_nothing_a_call_app_never_shares() {
    let now = Local.timestamp_opt(START + 60, 0).unwrap();
    let mut view = busy_pc();
    view.open_apps = vec!["ms-teams.exe".into()];
    view.windows_mic_muted = Some(true);
    let words = pc_tab(&view, 2, now);
    assert_eq!(words.line, "Teams is open");
    assert_eq!(words.cards[0].label, "Mic in Windows");
    assert_eq!(words.cards[0].value, "Muted");
    assert_eq!(words.cards[1].sub, "Calls stay smooth");
    assert!(words.side.is_empty());
    // No call app: it says a browser call can't be told apart
    view.open_apps.clear();
    assert!(pc_tab(&view, 2, now)
        .line
        .starts_with("No call app is open"));
}

#[test]
fn this_pc_waits_for_windows_and_never_shows_a_made_up_figure() {
    let now = Local.timestamp_opt(START + 60, 0).unwrap();
    let words = pc_tab(&View::default(), 3, now);
    assert!(words.cards.iter().all(|card| card.value == "–"));
    assert_eq!(words.tip_tone, "neutral");
    assert!(words.cpu_chart.is_empty());
    let words = pc_tab(&busy_pc(), 3, now);
    let labels: Vec<&str> = words.cards.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(
        labels,
        ["Processor", "Graphics card", "Memory", "Free space"]
    );
    assert_eq!(words.cards[0].value, "42%");
}

#[test]
fn a_chart_line_reaches_both_edges_at_any_width() {
    let line = deck_app::stats::widened("M0.0 9.5 L320.0 90.0 L640.0 180.0", 1000.0);
    assert_eq!(line, "M0.0 9.5 L500.0 90.0 L1000.0 180.0");
    // The dashed line's own spacing (one point to a letter), and no line at all
    assert_eq!(
        deck_app::stats::widened("M0 12.0 L640 12.0", 320.0),
        "M0.0 12.0 L320.0 12.0"
    );
    assert_eq!(deck_app::stats::widened("", 500.0), "");
}
