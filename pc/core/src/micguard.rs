//! Mic Guard's thinking, with no microphone and no OBS in sight.
//!
//! It is fed one level reading at a time (OBS sends 20 a second) and decides whether a
//! person is talking. Nothing is recorded: a reading is a single number, and readings
//! older than a few seconds are thrown away. Everything here is plain arithmetic, so it
//! is tested on any computer.

use std::collections::VecDeque;

use serde_json::Value;

/// The quietest level there is.
pub const SILENCE_DB: f64 = -100.0;
/// How often OBS sends a level.
pub const FRAME_SECONDS: f64 = 0.05;
/// A voice must stand at least this far above the room's noise.
pub const MIN_GAP_DB: f64 = 10.0;

/// OBS sends a level as a multiplier from 0 to 1. People think in decibels.
pub fn to_db(level: f64) -> f64 {
    if level <= 0.0 {
        SILENCE_DB
    } else {
        (20.0 * level.log10()).max(SILENCE_DB)
    }
}

/// The real level of one input in OBS's meter event, even while that input is muted.
///
/// Each channel is [magnitude, peak, input peak]. The first two drop to zero when the
/// input is muted; the third doesn't. `None` means OBS sent no channels for this input.
pub fn input_peak_db(meter: &Value) -> Option<f64> {
    loudest_db(meter, &[2])
}

/// The highest this input reached, as it came in or as OBS sends it on: a mic OBS makes
/// louder crackles too, though its own peak is fine.
pub fn highest_peak_db(meter: &Value) -> Option<f64> {
    loudest_db(meter, &[1, 2])
}

fn loudest_db(meter: &Value, places: &[usize]) -> Option<f64> {
    let peaks: Vec<f64> = meter
        .get("inputLevelsMul")?
        .as_array()?
        .iter()
        .filter_map(|channel| channel.as_array().filter(|c| c.len() >= 3))
        .flat_map(|channel| places.iter().filter_map(|place| channel[*place].as_f64()))
        .collect();
    peaks.into_iter().reduce(f64::max).map(to_db)
}

/// The value that `percent` of the readings sit at or below.
pub fn percentile(values: &[f64], percent: f64) -> f64 {
    let mut ordered = values.to_vec();
    ordered.sort_by(f64::total_cmp);
    let place = (percent / 100.0 * ordered.len() as f64).ceil() as i64 - 1;
    let index = place.clamp(0, ordered.len() as i64 - 1) as usize;
    ordered[index]
}

/// What a quiet room and a talking person look like on this mic.
#[derive(Clone, Debug, PartialEq)]
pub struct Calibration {
    pub quiet_db: f64,
    pub talk_db: f64,
    pub threshold_db: f64,
    pub usable: bool,
    /// Why it isn't usable, in plain words.
    pub reason: String,
}

/// Pick the level that separates this room's noise from this person's voice.
pub fn calibrate(quiet: &[f64], talking: &[f64]) -> Calibration {
    let refuse = |quiet_db, talk_db, reason: String| Calibration {
        quiet_db,
        talk_db,
        threshold_db: 0.0,
        usable: false,
        reason,
    };
    if quiet.is_empty() || talking.is_empty() {
        return refuse(SILENCE_DB, SILENCE_DB, "OBS sent no level readings.".into());
    }
    let quiet_db = percentile(quiet, 95.0); // about the noisiest the room gets by itself
    let talk_db = percentile(talking, 75.0); // a typical loud moment of speech
    if talk_db <= SILENCE_DB + 1.0 {
        let reason = "The meter stayed at zero while you talked.".into();
        return refuse(quiet_db, talk_db, reason);
    }
    let gap = talk_db - quiet_db;
    if gap < MIN_GAP_DB {
        let reason = format!(
            "Your voice was only {gap:.0} dB above the room's noise; we need {MIN_GAP_DB:.0}."
        );
        return refuse(quiet_db, talk_db, reason);
    }
    // Sit 40% of the way from noise to voice, but never far below the voice itself: a
    // mic with a noise gate reads as total silence when nobody talks.
    let threshold_db = (quiet_db + (gap * 0.4).max(6.0)).max(talk_db - 25.0);
    Calibration {
        quiet_db,
        talk_db,
        threshold_db,
        usable: true,
        reason: String::new(),
    }
}

/// Says "talking" once enough steady sound has been heard recently.
///
/// Steady means readings above the threshold in an unbroken run of at least `steady`
/// seconds. A key press or a single cough is shorter than that, or doesn't add up to
/// `needed` seconds inside the last `window` seconds.
#[derive(Clone, Debug)]
pub struct TalkDetector {
    pub threshold_db: f64,
    pub window: f64,
    pub needed: f64,
    pub steady: f64,
    pub frame: f64,
    /// When the talking we noticed began.
    pub started_at: Option<f64>,
    readings: VecDeque<(f64, bool)>,
}

impl TalkDetector {
    pub fn new(threshold_db: f64) -> TalkDetector {
        TalkDetector::with(threshold_db, 3.0, 1.5)
    }

    /// With its own window and the talking needed inside it.
    pub fn with(threshold_db: f64, window: f64, needed: f64) -> TalkDetector {
        TalkDetector {
            threshold_db,
            window,
            needed,
            steady: 0.15,
            frame: FRAME_SECONDS,
            started_at: None,
            readings: VecDeque::new(),
        }
    }

    pub fn reset(&mut self) {
        self.readings.clear();
        self.started_at = None;
    }

    /// Take one reading. True while the person counts as talking.
    pub fn feed(&mut self, now: f64, level_db: f64) -> bool {
        if self
            .readings
            .back()
            .is_some_and(|(last, _)| now - last > 10.0 * self.frame)
        {
            self.reset(); // the readings stopped for a while; don't join the two halves
        }
        self.readings
            .push_back((now, level_db >= self.threshold_db));
        while self
            .readings
            .front()
            .is_some_and(|(moment, _)| *moment < now - self.window)
        {
            self.readings.pop_front();
        }

        let mut heard = 0.0;
        let mut first_run_start: Option<f64> = None;
        let mut run_start: Option<f64> = None;
        let mut run_end = 0.0;
        let mut close_run = |run_start: Option<f64>, run_end: f64| {
            if let Some(start) = run_start {
                let length = run_end - start + self.frame;
                if length >= self.steady {
                    heard += length;
                    first_run_start.get_or_insert(start);
                }
            }
        };
        for (moment, loud) in &self.readings {
            if *loud {
                run_start.get_or_insert(*moment);
                run_end = *moment;
            } else {
                close_run(run_start, run_end);
                run_start = None;
            }
        }
        close_run(run_start, run_end);

        let talking = heard >= self.needed;
        self.started_at = if talking { first_run_start } else { None };
        talking
    }
}

/// At this or above, a mic hit the top: past it OBS cuts the sound off, and it crackles.
pub const TOP_DB: f64 = -1.0;

/// Says "too loud" once a mic keeps hitting the top: in 5 separate seconds of the last 20.
/// One laugh or a bump on the desk is over sooner. It's fine again after 15 seconds
/// without a hit.
#[derive(Clone, Debug, Default)]
pub struct TooLoud {
    /// The moments it hit the top, a second apart at least.
    hits: VecDeque<f64>,
    last_hit: f64,
    loud: bool,
}

impl TooLoud {
    pub const HITS: usize = 5;
    pub const WINDOW: f64 = 20.0;
    pub const FINE_AFTER: f64 = 15.0;

    pub fn reset(&mut self) {
        *self = TooLoud::default();
    }

    /// Take one reading. True while the mic is too loud.
    pub fn feed(&mut self, now: f64, peak_db: f64) -> bool {
        if peak_db >= TOP_DB {
            self.last_hit = now;
            if self.hits.back().is_none_or(|hit| now - hit >= 1.0) {
                self.hits.push_back(now);
            }
        }
        while self
            .hits
            .front()
            .is_some_and(|hit| *hit < now - Self::WINDOW)
        {
            self.hits.pop_front();
        }
        if now - self.last_hit >= Self::FINE_AFTER {
            self.reset();
        } else if self.hits.len() >= Self::HITS {
            self.loud = true;
        }
        self.loud
    }
}

/// The one alert Mic Guard exists for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TalkingWhileMuted {
    /// When the talking began.
    pub started_at: f64,
    /// When we were sure.
    pub noticed_at: f64,
}

impl TalkingWhileMuted {
    pub fn seconds_to_notice(&self) -> f64 {
        self.noticed_at - self.started_at
    }
}

/// Turns level readings and mute changes into at most one alert per stretch of talking.
#[derive(Clone, Debug)]
pub struct MicGuard {
    pub detector: TalkDetector,
    pub muted: bool,
    pub rearm_after: f64,
    alerted: bool,
    meant_it: bool,
    last_talk: f64,
    /// No alert before this time (Pause for 10 minutes); 0 when not paused.
    paused_until: f64,
}

impl MicGuard {
    pub fn new(detector: TalkDetector, muted: bool) -> MicGuard {
        MicGuard {
            detector,
            muted,
            rearm_after: 1.0,
            alerted: false,
            meant_it: false,
            last_talk: 0.0,
            paused_until: 0.0,
        }
    }

    /// No alert until `until` (on the same clock as `feed`); it turns back on by itself.
    pub fn pause_until(&mut self, until: f64) {
        self.paused_until = until;
        self.reset();
    }

    /// Back on now.
    pub fn resume(&mut self) {
        self.paused_until = 0.0;
        self.reset();
    }

    pub fn paused(&self, now: f64) -> bool {
        now < self.paused_until
    }

    /// Forget what was heard, ready for a fresh alert.
    pub fn reset(&mut self) {
        self.detector.reset();
        self.alerted = false;
    }

    /// The mic was muted or unmuted in OBS.
    pub fn set_muted(&mut self, muted: bool) {
        if muted != self.muted {
            self.muted = muted;
            self.meant_it = false;
            self.reset(); // only talking after the mute counts
        }
    }

    /// The streamer said the mute is on purpose: stay quiet until the mic is unmuted.
    pub fn meant_it(&mut self) {
        self.meant_it = true;
    }

    /// Take one reading. Gives an alert the moment one is due.
    pub fn feed(&mut self, now: f64, level_db: f64) -> Option<TalkingWhileMuted> {
        let talking = self.detector.feed(now, level_db);
        if !self.muted || self.meant_it || self.paused(now) {
            return None;
        }
        if talking {
            self.last_talk = now;
            if !self.alerted {
                self.alerted = true;
                let started_at = self.detector.started_at.unwrap_or(now);
                return Some(TalkingWhileMuted {
                    started_at,
                    noticed_at: now,
                });
            }
        } else if self.alerted && now - self.last_talk >= self.rearm_after {
            self.alerted = false; // they went quiet; the next stretch of talking alerts again
        }
        None
    }
}
