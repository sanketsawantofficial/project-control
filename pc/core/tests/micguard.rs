//! Mic Guard's thinking, fed with made-up level readings (the twin of
//! tests/test_micguard.py).

use deck_core::micguard::{
    calibrate, highest_peak_db, input_peak_db, to_db, MicGuard, TalkDetector, TooLoud, SILENCE_DB,
};
use serde_json::json;

const FRAME: f64 = 0.05;
const ROOM: f64 = -55.0; // a quiet room with a laptop fan
const VOICE: f64 = -20.0;
const THRESHOLD: f64 = -40.0;

/// Level readings 20 times a second: "quiet", "talking" (words with short gaps),
/// "typing" (one loud click five times a second) or "cough" (half a second of noise).
fn readings(pattern: &str, seconds: f64, start: f64) -> Vec<(f64, f64)> {
    let count = (seconds / FRAME).round() as usize;
    (0..count)
        .map(|i| {
            let now = start + i as f64 * FRAME;
            let loud = match pattern {
                "talking" => i % 8 < 6, // 0.3 s of voice, 0.1 s of gap
                "typing" => i % 4 == 0,
                "cough" => i < 10,
                _ => false,
            };
            (now, if loud { VOICE } else { ROOM })
        })
        .collect()
}

fn first_talking(detector: &mut TalkDetector, stream: &[(f64, f64)]) -> Option<f64> {
    stream
        .iter()
        .find(|(now, level)| detector.feed(*now, *level))
        .map(|(now, _)| *now)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn levels_become_decibels() {
    assert_eq!(to_db(1.0), 0.0);
    assert!(close(to_db(0.1), -20.0));
    assert_eq!(to_db(0.0), SILENCE_DB);
    assert_eq!(to_db(-1.0), SILENCE_DB);
}

#[test]
fn the_real_level_of_a_muted_input_is_the_third_number() {
    let muted =
        json!({"inputName": "Mic/Aux", "inputLevelsMul": [[0.0, 0.0, 0.1], [0.0, 0.0, 0.05]]});
    assert!(close(input_peak_db(&muted).unwrap(), -20.0));
    assert_eq!(
        input_peak_db(&json!({"inputName": "Mic/Aux", "inputLevelsMul": []})),
        None
    );
    assert_eq!(input_peak_db(&json!({"inputName": "Mic/Aux"})), None);
}

#[test]
fn a_mic_obs_makes_louder_is_read_after_obs() {
    // Fine as it comes in (-20 dB), at the top as OBS sends it on
    let boosted = json!({"inputLevelsMul": [[0.5, 1.0, 0.1], [0.5, 0.9, 0.1]]});
    assert_eq!(highest_peak_db(&boosted), Some(0.0));
    assert!(close(input_peak_db(&boosted).unwrap(), -20.0));
}

/// Readings 20 times a second for `seconds`, at the top for the first `at_top` of each one.
/// Gives when the mic first counted as too loud.
fn loud_at(loud: &mut TooLoud, from: f64, seconds: usize, at_top: usize) -> Option<f64> {
    let mut first = None;
    for reading in 0..seconds * 20 {
        let now = from + reading as f64 * FRAME;
        let db = if reading % 20 < at_top { -0.2 } else { VOICE };
        if loud.feed(now, db) && first.is_none() {
            first = Some(now);
        }
    }
    first
}

#[test]
fn a_mic_that_keeps_hitting_the_top_is_too_loud_and_one_shout_isnt() {
    let mut loud = TooLoud::default();
    assert_eq!(loud_at(&mut loud, 100.0, 60, 0), None, "a normal voice");
    // Three seconds of shouting, once a minute
    for minute in 0..5 {
        let at = 200.0 + f64::from(minute) * 60.0;
        assert_eq!(loud_at(&mut loud, at, 3, 20), None);
        assert_eq!(loud_at(&mut loud, at + 3.0, 57, 0), None);
    }
    // At the top a little in each second: too loud from the fifth
    let at = loud_at(&mut loud, 600.0, 10, 2).expect("too loud");
    assert!((604.0..605.0).contains(&at), "{at}");
    // Fine again 15 seconds after the last time
    assert!(loud.feed(620.0, VOICE), "only 11 seconds");
    assert!(!loud.feed(625.0, VOICE));
}

#[test]
fn a_quiet_room_is_not_talking() {
    let mut detector = TalkDetector::new(THRESHOLD);
    assert_eq!(
        first_talking(&mut detector, &readings("quiet", 30.0, 0.0)),
        None
    );
}

#[test]
fn steady_talking_is_noticed_in_about_two_seconds() {
    let mut detector = TalkDetector::new(THRESHOLD);
    let noticed = first_talking(&mut detector, &readings("talking", 10.0, 0.0)).unwrap();
    assert!((1.5..=3.0).contains(&noticed), "{noticed}");
    assert!(close(detector.started_at.unwrap(), 0.0));
}

#[test]
fn typing_is_not_talking() {
    let mut detector = TalkDetector::new(THRESHOLD);
    assert_eq!(
        first_talking(&mut detector, &readings("typing", 60.0, 0.0)),
        None
    );
}

#[test]
fn a_cough_is_not_talking() {
    let mut detector = TalkDetector::new(THRESHOLD);
    assert_eq!(
        first_talking(&mut detector, &readings("cough", 10.0, 0.0)),
        None
    );
}

#[test]
fn talking_ends_a_few_seconds_after_the_voice_stops() {
    let mut detector = TalkDetector::new(THRESHOLD);
    let while_talking: Vec<bool> = readings("talking", 5.0, 0.0)
        .into_iter()
        .map(|(now, level)| detector.feed(now, level))
        .collect();
    assert!(while_talking.last().copied().unwrap());
    let afterwards: Vec<bool> = readings("quiet", 4.0, 5.0)
        .into_iter()
        .map(|(now, level)| detector.feed(now, level))
        .collect();
    assert!(afterwards[0], "the last words are still within the window");
    assert!(!afterwards.last().copied().unwrap());
    assert_eq!(detector.started_at, None);
}

#[test]
fn a_gap_in_the_readings_starts_over() {
    let mut detector = TalkDetector::new(THRESHOLD);
    for (now, level) in readings("talking", 1.4, 0.0) {
        assert!(!detector.feed(now, level));
    }
    // OBS stops sending for a while (the input went inactive), then talking resumes
    let noticed = first_talking(&mut detector, &readings("talking", 5.0, 10.0)).unwrap();
    assert!(noticed >= 11.5, "{noticed}");
}

#[test]
fn no_alert_while_the_mic_is_live() {
    let mut guard = MicGuard::new(TalkDetector::new(THRESHOLD), false);
    assert!(readings("talking", 10.0, 0.0)
        .into_iter()
        .all(|(now, level)| guard.feed(now, level).is_none()));
}

#[test]
fn one_alert_per_stretch_of_talking_while_muted() {
    let mut guard = MicGuard::new(TalkDetector::new(THRESHOLD), true);
    let alerts: Vec<_> = readings("talking", 10.0, 0.0)
        .into_iter()
        .filter_map(|(now, level)| guard.feed(now, level))
        .collect();
    assert_eq!(alerts.len(), 1);
    assert!(close(alerts[0].started_at, 0.0));
    assert!((1.5..=3.0).contains(&alerts[0].seconds_to_notice()));
}

#[test]
fn it_alerts_again_after_a_pause() {
    let mut guard = MicGuard::new(TalkDetector::new(THRESHOLD), true);
    let mut alerts = Vec::new();
    for (start, pattern) in [(0.0, "talking"), (6.0, "quiet"), (12.0, "talking")] {
        for (now, level) in readings(pattern, 6.0, start) {
            alerts.extend(guard.feed(now, level));
        }
    }
    assert_eq!(alerts.len(), 2);
    assert!(close(alerts[1].started_at, 12.0));
}

#[test]
fn only_talking_after_the_mute_counts() {
    let mut guard = MicGuard::new(TalkDetector::new(THRESHOLD), false);
    for (now, level) in readings("talking", 5.0, 0.0) {
        assert!(guard.feed(now, level).is_none());
    }
    guard.set_muted(true); // muted in the middle of a sentence
    let alerts: Vec<_> = readings("talking", 5.0, 5.0)
        .into_iter()
        .filter_map(|(now, level)| guard.feed(now, level))
        .collect();
    assert_eq!(alerts.len(), 1);
    assert!(alerts[0].started_at >= 5.0);
}

#[test]
fn meant_it_keeps_quiet_until_the_next_mute() {
    let mut guard = MicGuard::new(TalkDetector::new(THRESHOLD), true);
    guard.meant_it();
    assert!(readings("talking", 6.0, 0.0)
        .into_iter()
        .all(|(now, level)| guard.feed(now, level).is_none()));
    guard.set_muted(false);
    guard.set_muted(true);
    let alerts: Vec<_> = readings("talking", 6.0, 6.0)
        .into_iter()
        .filter_map(|(now, level)| guard.feed(now, level))
        .collect();
    assert_eq!(alerts.len(), 1);
}

#[test]
fn calibration_sits_between_the_room_and_the_voice() {
    let quiet: Vec<f64> = (0..100).map(|i| ROOM + f64::from(i % 5)).collect();
    let talking: Vec<f64> = (0..100).map(|i| VOICE - f64::from(i % 10)).collect();
    let result = calibrate(&quiet, &talking);
    assert!(result.usable);
    assert!(result.quiet_db < result.threshold_db && result.threshold_db < result.talk_db);
}

#[test]
fn calibration_refuses_a_voice_it_cannot_tell_from_the_room() {
    let result = calibrate(&[-30.0; 100], &[-25.0; 100]);
    assert!(!result.usable);
    assert!(result.reason.contains("above the room"));
}

#[test]
fn calibration_says_when_the_meter_shows_nothing() {
    let result = calibrate(&[SILENCE_DB; 100], &[SILENCE_DB; 100]);
    assert!(!result.usable);
    assert!(result.reason.contains("zero"));
    assert!(!calibrate(&[], &[]).usable);
}

#[test]
fn a_noise_gate_does_not_drag_the_threshold_to_the_floor() {
    // With a noise gate in OBS, a quiet room reads as total silence
    let result = calibrate(&[SILENCE_DB; 100], &[VOICE; 100]);
    assert!(result.usable);
    assert!(close(result.threshold_db, VOICE - 25.0));
}

#[test]
fn a_paused_guard_says_nothing_then_turns_back_on_by_itself() {
    let mut guard = MicGuard::new(TalkDetector::new(-40.0), true);
    guard.pause_until(10.0);
    let mut now = 0.0;
    while now < 9.0 {
        assert!(guard.feed(now, -10.0).is_none(), "paused at {now}");
        now += 0.1;
    }
    assert!(guard.paused(9.5));
    let mut warned = false;
    while now < 14.0 {
        warned |= guard.feed(now, -10.0).is_some();
        now += 0.1;
    }
    assert!(warned, "back on after the pause");
}
