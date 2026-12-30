//! The check before going live: what
//! would embarrass you on stream, said before it does.
//!
//! It reads only what the live state already follows: nothing new is asked of OBS, so
//! it's instant. A problem names itself in plain words and, where the PC can put it right
//! in one tap, says how ("Unmute"). Going live anyway is always the person's call. The
//! check is part of the safety net: free forever.

use serde_json::{json, Value};

use crate::deck::Settings;
use crate::live::Live;

/// No sound from the mic for this long, while unmuted, is worth a word.
pub const QUIET_SECONDS: f64 = 30.0;

/// A length of time as a person says it: "45 seconds", "15 minutes", "2 hours" (beta.10's
/// hand test: Home said "908 seconds").
pub fn long_words(seconds: u64) -> String {
    match seconds {
        0..=119 => format!("{seconds} seconds"),
        120..=7199 => format!("{} minutes", seconds / 60),
        _ => format!("{} hours", seconds / 3600),
    }
}

/// How long the check's mic test listens (flow review item 44).
pub const MIC_TEST_SECONDS: u64 = 5;
/// Below this, the test heard nothing.
pub const MIC_TEST_SILENT_DB: f64 = crate::live::SILENT_DB;
/// Below this, speech is quiet: viewers may have to turn up.
pub const MIC_TEST_QUIET_DB: f64 = -35.0;
/// At this or above, the mic hit the top and may crackle.
pub const MIC_TEST_LOUD_DB: f64 = crate::micguard::TOP_DB;

/// What the mic test heard, in plain words: `true` when the mic works. Only the
/// loudest level counts, so a pause for breath doesn't fail it.
pub fn mic_test_result(heard: &[f64]) -> (bool, &'static str) {
    let Some(loudest) = heard.iter().copied().reduce(f64::max) else {
        return (
            false,
            "OBS sent no levels from your mic. Is it switched on in OBS?",
        );
    };
    if loudest <= MIC_TEST_SILENT_DB {
        (
            false,
            "I didn't hear anything. Is your mic plugged in and picked in OBS?",
        )
    } else if loudest >= MIC_TEST_LOUD_DB {
        (
            true,
            "Your mic works, but it hit the top and may crackle. Turn it down a little.",
        )
    } else if loudest < MIC_TEST_QUIET_DB {
        (
            true,
            "Your mic works, but you sound quiet. Turn it up a little or move closer.",
        )
    } else {
        (true, "Your mic works and you sound good.")
    }
}

/// One line of the check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    pub id: &'static str,
    pub ok: bool,
    pub words: String,
    /// What the PC can do about it: "unmute", "replay" or "micguard"; empty if nothing.
    pub fix: &'static str,
    /// The button for the fix: "Unmute".
    pub fix_words: &'static str,
}

impl Check {
    fn passed(id: &'static str, words: impl Into<String>) -> Check {
        Check {
            id,
            ok: true,
            words: words.into(),
            fix: "",
            fix_words: "",
        }
    }

    fn problem(id: &'static str, words: impl Into<String>) -> Check {
        Check {
            ok: false,
            ..Check::passed(id, words)
        }
    }

    pub(crate) fn fixable(
        id: &'static str,
        words: impl Into<String>,
        fix: &'static str,
        fix_words: &'static str,
    ) -> Check {
        Check {
            fix,
            fix_words,
            ..Check::problem(id, words)
        }
    }

    /// As the phone gets it: `id`, `ok`, `words`, and `fix` with `fixWords` when the PC
    /// can put it right.
    pub fn to_json(&self) -> Value {
        let mut data = json!({"id": self.id, "ok": self.ok, "words": self.words});
        if !self.fix.is_empty() {
            data["fix"] = json!(self.fix);
            data["fixWords"] = json!(self.fix_words);
        }
        data
    }
}

/// Every check, passed or not, in the order the person reads them. `vertical`: for the
/// vertical stream (it shares the mic and Mic Guard with the main one). `practice`: the
/// app is on the stand-in OBS, not the real one.
pub fn before_live(
    live: Option<&Live>,
    settings: &Settings,
    practice: bool,
    vertical: bool,
) -> Vec<Check> {
    let Some(live) = live else {
        return vec![Check::problem("obs", "OBS is closed.")];
    };
    let state = live.state();
    let on_air = match (&state.vertical, vertical) {
        (Some(canvas), true) => canvas.streaming,
        _ => state.stream != "off",
    };
    if on_air {
        return vec![Check::passed("live", "You're live.")]; // nothing to hold back
    }
    let mut checks = vec![if practice {
        Check::problem(
            "practice",
            "This is practice mode: the stand-in OBS, not your real one.",
        )
    } else {
        Check::passed("practice", "Your real OBS, not practice mode.")
    }];
    match (&state.mic, state.mic_muted) {
        (None, _) => checks.push(Check::problem(
            "mic",
            "OBS has no mic set up, so nobody would hear you.",
        )),
        (Some(_), true) => checks.push(Check::fixable(
            "mic",
            "Your mic is muted.",
            "unmute",
            "Unmute",
        )),
        (Some(_), false) => {
            checks.push(Check::passed("mic", "Your mic is on."));
            let quiet = live.seconds_since_sound();
            if quiet >= QUIET_SECONDS {
                checks.push(Check::problem(
                    "sound",
                    format!(
                        "No sound from your mic for {}. Is it plugged in?",
                        long_words(quiet as u64)
                    ),
                ));
            }
        }
    }
    let is_break = settings
        .panic
        .iter()
        .any(|step| step.id == "scene" && step.field("name") == Some(state.scene.as_str()));
    if !state.scene.is_empty() && is_break {
        checks.push(Check::problem(
            "scene",
            format!("Your break scene, {}, is on air.", state.scene),
        ));
    } else if !state.scene.is_empty() {
        checks.push(Check::passed("scene", format!("Showing: {}.", state.scene)));
    }
    let clips = settings
        .profile()
        .every_key()
        .iter()
        .flat_map(|key| key.steps())
        .any(|step| step.id == "replay.save");
    if clips {
        checks.push(match state.replay {
            Some(false) => Check::fixable(
                "replay",
                "The replay buffer is off, so Clip won't save.",
                "replay",
                "Start it",
            ),
            None => Check::problem(
                "replay",
                "The replay buffer isn't set up in OBS, so Clip won't save. \
                 In OBS: Settings › Output › Replay Buffer.",
            ),
            Some(true) => Check::passed("replay", "The replay buffer is on: Clip will save."),
        });
    }
    let note = settings.next_time.trim();
    if !note.is_empty() {
        checks.push(Check::passed(
            "note",
            format!("Your note from last time: {note}"),
        ));
    }
    checks.push(if settings.mic_guard.on {
        Check::passed("micguard", "Mic Guard is on.")
    } else {
        Check::fixable("micguard", "Mic Guard is off.", "micguard", "Turn on")
    });
    checks
}

/// Under this much free space where OBS records, in MB, the check says so: about
/// half an hour of a 6000 kbps recording (6000 kbps is 45 MB a minute).
pub const LOW_DISK_MB: f64 = 2048.0;

/// The recording space line, if it belongs: OBS has said how much is free, the person
/// isn't live, and the deck records or saves clips (or space is low anyway).
pub fn disk_space(checks: &[Check], settings: &Settings, free_mb: Option<f64>) -> Option<Check> {
    let free = free_mb?;
    if checks
        .iter()
        .any(|check| check.id == "live" || check.id == "obs")
    {
        return None;
    }
    let gb = free / 1024.0;
    let words = if gb >= 10.0 {
        format!("{gb:.0} GB")
    } else {
        format!("{gb:.1} GB")
    };
    if free < LOW_DISK_MB {
        return Some(Check::problem(
            "disk",
            format!("Only {words} free where OBS records. A recording or clip may stop."),
        ));
    }
    let saves = settings
        .profile()
        .every_key()
        .iter()
        .flat_map(|key| key.steps())
        .any(|step| step.id.starts_with("record.") || step.id == "replay.save");
    saves.then(|| Check::passed("disk", format!("{words} free for recordings and clips.")))
}

/// The checks that didn't pass.
pub fn problems(checks: &[Check]) -> Vec<Check> {
    checks.iter().filter(|check| !check.ok).cloned().collect()
}
