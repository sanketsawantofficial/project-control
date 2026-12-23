//! Stream health (owner's pick, 16 December 2026): while live, the phones warn when OBS
//! drops frames, the sending speed falls well below its usual, OBS sends nothing, or OBS
//! is reconnecting to the stream server.
//!
//! It judges only what OBS's own stream status says (`GetStreamStatus`, read every 2 s
//! while live): never a guess. Each warning clears by itself once the figures recover,
//! a little above where it was raised, so it doesn't flicker on the line.

use std::collections::{BTreeMap, VecDeque};

use crate::live::Alert;

/// Frames dropped: share of frames lost in the last [`WINDOW`].
pub const DROPPED: &str = "stream_dropped";
/// The sending speed fell, or OBS sends nothing at all.
pub const SPEED: &str = "stream_speed";
/// OBS lost the stream server and is trying again.
pub const RECONNECTING: &str = "stream_reconnecting";

/// Every kind this module raises, in the order a person should read them.
pub const KINDS: [&str; 3] = [RECONNECTING, SPEED, DROPPED];

/// How far back each judgement looks, in seconds.
pub const WINDOW: f64 = 10.0;
/// Dropped frames warn at this share of the window's frames…
pub const DROPPED_WARN: f64 = 2.0;
/// …and at least this many frames, so a single hiccup at the start doesn't warn.
pub const DROPPED_LEAST: u64 = 10;
/// The warning goes once the window's share is under this.
pub const DROPPED_CLEAR: f64 = 0.5;
/// The speed warns under this share of its usual…
pub const SPEED_WARN: f64 = 0.5;
/// …and the warning goes at this share or above.
pub const SPEED_CLEAR: f64 = 0.75;
/// No speed judgement until the stream has settled for this long (OBS ramps up).
pub const SETTLE: f64 = 20.0;
/// A usual speed under this (kbps) is too low to judge a fall from.
pub const SLOWEST_USUAL: f64 = 300.0;
/// Nothing sent for this long while live warns, settled or not.
pub const NOTHING_FOR: f64 = 6.0;
/// How "sent nothing" begins, so a fall in speed can replace it.
const NOTHING_WORDS: &str = "OBS has sent nothing for";
/// The usual speed: the middle of the healthy readings over this long.
const USUAL_OVER: f64 = 180.0;

/// One look at OBS's stream status.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// Seconds since any fixed start; only differences count.
    pub at: f64,
    /// `outputBytes`: everything sent this stream.
    pub bytes: u64,
    /// `outputSkippedFrames`: frames dropped this stream.
    pub skipped: u64,
    /// `outputTotalFrames`: frames this stream.
    pub total: u64,
    /// `outputReconnecting`.
    pub reconnecting: bool,
}

/// The stream's health while live: the recent looks, the usual speed, the warnings up.
#[derive(Clone, Debug, Default)]
pub struct Health {
    looks: VecDeque<Sample>,
    /// Speeds (at, kbps) read while the speed was fine, for the usual.
    healthy: VecDeque<(f64, f64)>,
    /// When the first look of this stream came.
    since: Option<f64>,
    /// When OBS last sent something.
    last_sent: Option<f64>,
    /// Warnings showing now: kind and words.
    up: BTreeMap<&'static str, String>,
}

impl Health {
    pub fn new() -> Health {
        Health::default()
    }

    /// Warnings showing now: kind and words.
    pub fn alerts(&self) -> &BTreeMap<&'static str, String> {
        &self.up
    }

    /// The stream ended (or OBS went away): every warning goes, and the next stream
    /// starts afresh.
    pub fn stop(&mut self) -> Vec<Alert> {
        let gone = self.up.keys().map(|kind| Alert::Cleared { kind }).collect();
        *self = Health::default();
        gone
    }

    /// A new look at OBS's stream status: the warnings raised, changed or cleared.
    pub fn feed(&mut self, look: Sample) -> Vec<Alert> {
        // A new stream (OBS's counts went back) starts afresh
        if let Some(last) = self.looks.back() {
            if look.bytes < last.bytes || look.total < last.total || look.at < last.at {
                let mut changes = self.stop();
                changes.extend(self.feed(look));
                return changes;
            }
        }
        let since = *self.since.get_or_insert(look.at);
        let sent_more = self.looks.back().is_none_or(|last| look.bytes > last.bytes);
        if sent_more {
            self.last_sent = Some(look.at);
        }
        self.looks.push_back(look);
        while self
            .looks
            .front()
            .is_some_and(|first| look.at - first.at > WINDOW)
        {
            self.looks.pop_front();
        }

        let mut changes = Vec::new();
        changes.extend(self.reconnecting(look));
        changes.extend(self.dropped());
        changes.extend(self.speed(look, since));
        changes
    }

    fn reconnecting(&mut self, look: Sample) -> Vec<Alert> {
        if look.reconnecting {
            self.raise(
                RECONNECTING,
                "OBS lost the stream server and is trying to reconnect.".into(),
            )
        } else {
            self.clear(RECONNECTING)
        }
    }

    /// Frames lost over the window, as a share of its frames.
    fn dropped(&mut self) -> Vec<Alert> {
        let (Some(first), Some(last)) = (self.looks.front(), self.looks.back()) else {
            return Vec::new();
        };
        let frames = last.total.saturating_sub(first.total);
        let lost = last.skipped.saturating_sub(first.skipped);
        if frames == 0 {
            return Vec::new();
        }
        let share = lost as f64 * 100.0 / frames as f64;
        if lost >= DROPPED_LEAST && share >= DROPPED_WARN {
            let text = format!(
                "Dropping frames: {} in the last {} seconds. Your upload may be struggling; a lower bitrate in OBS helps.",
                percent(share),
                WINDOW as u32
            );
            self.raise_once(DROPPED, text)
        } else if share < DROPPED_CLEAR {
            self.clear(DROPPED)
        } else {
            Vec::new()
        }
    }

    /// The window's speed against the usual one; nothing sent at all, settled or not.
    fn speed(&mut self, look: Sample, since: f64) -> Vec<Alert> {
        let quiet_for = look.at - self.last_sent.unwrap_or(since);
        if look.at - since >= NOTHING_FOR && quiet_for >= NOTHING_FOR {
            let text = format!(
                "{NOTHING_WORDS} {}. Check your internet.",
                crate::precheck::long_words(quiet_for.round() as u64)
            );
            return self.raise(SPEED, text);
        }
        let (Some(first), Some(last)) = (self.looks.front(), self.looks.back()) else {
            return Vec::new();
        };
        let span = last.at - first.at;
        // Half a window at least, so one slow reading can't warn
        if span < WINDOW / 2.0 {
            return Vec::new();
        }
        let kbps = last.bytes.saturating_sub(first.bytes) as f64 * 8.0 / 1000.0 / span;
        let settled = look.at - since >= SETTLE;
        let usual = self.usual();
        let changes = match usual {
            Some(usual) if settled && usual >= SLOWEST_USUAL && kbps < usual * SPEED_WARN => {
                let text = format!(
                    "Sending speed fell to {} kbps (usually {} kbps). Your internet may be busy.",
                    thousands(kbps),
                    thousands(usual)
                );
                // A fall replaces "sent nothing"; otherwise its first words stay
                if self
                    .up
                    .get(SPEED)
                    .is_some_and(|up| up.starts_with(NOTHING_WORDS))
                {
                    self.raise(SPEED, text)
                } else {
                    self.raise_once(SPEED, text)
                }
            }
            Some(usual) if kbps >= usual * SPEED_CLEAR => self.clear(SPEED),
            None => self.clear(SPEED),
            _ => Vec::new(),
        };
        if settled && !self.up.contains_key(SPEED) {
            self.healthy.push_back((look.at, kbps));
            while self
                .healthy
                .front()
                .is_some_and(|(at, _)| look.at - at > USUAL_OVER)
            {
                self.healthy.pop_front();
            }
        }
        changes
    }

    /// The middle of the healthy speeds; none until there are a few.
    fn usual(&self) -> Option<f64> {
        if self.healthy.len() < 5 {
            return None;
        }
        let mut speeds: Vec<f64> = self.healthy.iter().map(|(_, kbps)| *kbps).collect();
        speeds.sort_by(f64::total_cmp);
        Some(speeds[speeds.len() / 2])
    }

    /// Raise a warning, or change its words; nothing when it already says that.
    fn raise(&mut self, kind: &'static str, text: String) -> Vec<Alert> {
        if self.up.get(kind) == Some(&text) {
            return Vec::new();
        }
        self.up.insert(kind, text.clone());
        vec![Alert::Raised { kind, text }]
    }

    /// Raise a warning that isn't up yet; one that is keeps its first words, so the
    /// phone's banner doesn't change under the person's eyes every 2 seconds.
    fn raise_once(&mut self, kind: &'static str, text: String) -> Vec<Alert> {
        if self.up.contains_key(kind) {
            return Vec::new();
        }
        self.raise(kind, text)
    }

    fn clear(&mut self, kind: &'static str) -> Vec<Alert> {
        self.up
            .remove(kind)
            .map(|_| Alert::Cleared { kind })
            .into_iter()
            .collect()
    }
}

/// Whether a warning is one of the stream's (not Mic Guard's).
pub fn is_stream(kind: &str) -> bool {
    KINDS.contains(&kind)
}

/// "3.4%", one place after the point.
fn percent(share: f64) -> String {
    format!("{:.1}%", share)
}

/// "6,000", whole kbps with a comma every three places.
fn thousands(kbps: f64) -> String {
    let whole = kbps.round().max(0.0) as u64;
    let digits = whole.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A steady stream: `kbps` sent, `fps` frames a second, `dropped_per_look` lost each look.
    struct Stream {
        at: f64,
        bytes: u64,
        skipped: u64,
        total: u64,
        health: Health,
    }

    impl Stream {
        fn new() -> Stream {
            Stream {
                at: 0.0,
                bytes: 0,
                skipped: 0,
                total: 0,
                health: Health::new(),
            }
        }

        /// Two seconds at `kbps`, 30 frames a second, `lost` of them dropped.
        fn look(&mut self, kbps: u64, lost: u64) -> Vec<Alert> {
            self.look_with(kbps, lost, false)
        }

        fn look_with(&mut self, kbps: u64, lost: u64, reconnecting: bool) -> Vec<Alert> {
            self.at += 2.0;
            self.bytes += kbps * 1000 / 8 * 2;
            self.total += 60;
            self.skipped += lost;
            self.health.feed(Sample {
                at: self.at,
                bytes: self.bytes,
                skipped: self.skipped,
                total: self.total,
                reconnecting,
            })
        }

        /// `count` looks in a row, every change they made.
        fn looks(&mut self, count: usize, kbps: u64, lost: u64) -> Vec<Alert> {
            (0..count).flat_map(|_| self.look(kbps, lost)).collect()
        }
    }

    fn raised(changes: &[Alert], kind: &str) -> Option<String> {
        changes.iter().find_map(|change| match change {
            Alert::Raised { kind: k, text } if *k == kind => Some(text.clone()),
            _ => None,
        })
    }

    fn cleared(changes: &[Alert], kind: &str) -> bool {
        changes
            .iter()
            .any(|change| matches!(change, Alert::Cleared { kind: k } if *k == kind))
    }

    #[test]
    fn a_healthy_stream_never_warns() {
        let mut stream = Stream::new();
        assert!(stream.looks(300, 6000, 0).is_empty());
        // One frame lost now and then is no trouble
        assert!(stream.looks(30, 6000, 1).is_empty());
        assert!(stream.health.alerts().is_empty());
    }

    #[test]
    fn dropped_frames_warn_with_the_share_and_clear_once_they_stop() {
        let mut stream = Stream::new();
        stream.looks(20, 6000, 0);
        // 3 of every 60 frames: 5%
        let changes = stream.looks(5, 6000, 3);
        let text = raised(&changes, DROPPED).expect("a dropped-frames warning");
        assert!(
            text.starts_with("Dropping frames: 4.0% in the last 10 seconds."),
            "{text}"
        );
        // Still dropping: the same words, no second buzz
        assert!(raised(&stream.looks(3, 6000, 3), DROPPED).is_none());
        // It stops: the window empties of drops, and the warning goes
        let changes = stream.looks(6, 6000, 0);
        assert!(cleared(&changes, DROPPED));
        assert!(stream.health.alerts().is_empty());
    }

    #[test]
    fn a_few_dropped_frames_at_the_start_are_not_enough() {
        let mut stream = Stream::new();
        // 3 frames of the first 60: 5%, but under 10 frames
        assert!(stream.look(6000, 3).is_empty());
    }

    #[test]
    fn a_falling_speed_warns_against_its_usual_and_clears_when_back() {
        let mut stream = Stream::new();
        assert!(stream.looks(40, 6000, 0).is_empty());
        let changes = stream.looks(6, 2000, 0);
        let text = raised(&changes, SPEED).expect("a speed warning");
        assert!(text.contains("usually 6,000 kbps"), "{text}");
        assert!(text.starts_with("Sending speed fell to"), "{text}");
        // A low speed doesn't become the new usual
        stream.looks(100, 2000, 0);
        assert!(stream.health.alerts().contains_key(SPEED));
        let changes = stream.looks(6, 6000, 0);
        assert!(cleared(&changes, SPEED));
    }

    #[test]
    fn no_speed_judgement_while_the_stream_settles() {
        let mut stream = Stream::new();
        // OBS ramps up from low: no warning in the first seconds
        stream.looks(2, 800, 0);
        assert!(stream.looks(4, 6000, 0).is_empty());
    }

    #[test]
    fn a_low_bitrate_stream_is_not_judged() {
        let mut stream = Stream::new();
        stream.looks(40, 200, 0);
        assert!(stream.looks(10, 50, 0).is_empty());
    }

    #[test]
    fn nothing_sent_warns_after_six_seconds() {
        let mut stream = Stream::new();
        stream.looks(20, 6000, 0);
        assert!(stream.looks(2, 0, 0).is_empty()); // 4 s
        let changes = stream.look(0, 0); // 6 s
        let text = raised(&changes, SPEED).expect("a warning");
        assert_eq!(
            text,
            "OBS has sent nothing for 6 seconds. Check your internet."
        );
        // Its seconds count on
        let changes = stream.look(0, 0);
        assert!(raised(&changes, SPEED).unwrap().contains("8 seconds"));
        assert!(cleared(&stream.looks(6, 6000, 0), SPEED));
    }

    #[test]
    fn reconnecting_warns_while_obs_says_so() {
        let mut stream = Stream::new();
        stream.looks(5, 6000, 0);
        let changes = stream.look_with(6000, 0, true);
        assert!(raised(&changes, RECONNECTING).is_some());
        assert!(cleared(&stream.look(6000, 0), RECONNECTING));
    }

    #[test]
    fn stopping_clears_every_warning_and_starts_afresh() {
        let mut stream = Stream::new();
        stream.looks(20, 6000, 0);
        stream.looks(5, 6000, 5);
        assert!(!stream.health.alerts().is_empty());
        let gone = stream.health.stop();
        assert!(cleared(&gone, DROPPED));
        assert!(stream.health.alerts().is_empty());
        assert!(stream.health.stop().is_empty());
    }

    #[test]
    fn a_new_stream_in_obs_starts_afresh() {
        let mut stream = Stream::new();
        stream.looks(20, 6000, 0);
        stream.looks(5, 6000, 5);
        // OBS's counts start again from nothing
        stream.bytes = 0;
        stream.total = 0;
        stream.skipped = 0;
        let changes = stream.look(6000, 0);
        assert!(cleared(&changes, DROPPED));
        assert!(stream.health.alerts().is_empty());
    }

    #[test]
    fn words_read_well() {
        assert_eq!(thousands(6000.4), "6,000");
        assert_eq!(thousands(950.0), "950");
        assert_eq!(thousands(1234567.0), "1,234,567");
        assert_eq!(percent(3.456), "3.5%");
        assert!(is_stream(DROPPED) && !is_stream("mic_guard"));
    }
}
