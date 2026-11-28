//! Volumes as the phone's Levels sliders show them: 0 to 100, where OBS's own mixer
//! fader would sit, so the phone and OBS always agree on how far up a slider is (the
//! twin of project_control/core/levels.py).
//!
//! OBS draws its faders on a logarithmic scale (libobs, obs-audio-controls.c: the "log"
//! fader, with a 96 dB range and a 6 dB offset). 100 is 0 dB, 0 is silence, and the
//! middle of the slider is about -19 dB, as in OBS.

const RANGE_DB: f64 = 96.0;
const OFFSET_DB: f64 = 6.0;

fn span() -> f64 {
    ((RANGE_DB + OFFSET_DB) / OFFSET_DB).log10() // log10(17)
}

/// Where OBS's fader sits for this volume, 0 to 100.
pub fn fader_percent(db: f64) -> u8 {
    if db >= 0.0 {
        return 100;
    }
    if db <= -RANGE_DB {
        return 0;
    }
    let position = ((RANGE_DB + OFFSET_DB) / (OFFSET_DB - db)).log10() / span();
    // Python rounds halves to even; so does this, so both apps put a slider in one place
    (position * 100.0).round_ties_even().clamp(0.0, 100.0) as u8
}

/// The volume in dB for a fader position, 0 to 100 (0 is silence: -100 dB in OBS).
pub fn fader_db(percent: u8) -> f64 {
    if percent == 0 {
        return -100.0;
    }
    if percent >= 100 {
        return 0.0;
    }
    OFFSET_DB - (RANGE_DB + OFFSET_DB) * 10f64.powf(-span() * f64::from(percent) / 100.0)
}

/// An input's volume in dB from OBS's answer or event. Silence comes as no dB at all
/// (OBS can't send minus infinity), so the multiplier says it then.
pub fn volume_db(data: &serde_json::Value) -> f64 {
    if let Some(db) = data["inputVolumeDb"].as_f64().filter(|db| db.is_finite()) {
        return db;
    }
    match data["inputVolumeMul"].as_f64() {
        Some(mul) if mul > 0.0 => 20.0 * mul.log10(),
        _ => -100.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ends_of_the_fader() {
        for (db, percent) in [(0.0, 100), (-100.0, 0), (-96.0, 0), (12.0, 100)] {
            assert_eq!(fader_percent(db), percent, "{db} dB");
        }
    }

    #[test]
    fn the_middle_of_the_fader_is_where_obs_puts_it() {
        assert_eq!((fader_db(50) * 10.0).round() / 10.0, -18.7);
        assert_eq!(fader_db(0), -100.0);
        assert_eq!(fader_db(100), 0.0);
    }

    #[test]
    fn every_step_comes_back_as_itself() {
        for percent in (0..=100).step_by(5) {
            assert_eq!(fader_percent(fader_db(percent)), percent);
        }
    }

    #[test]
    fn the_fader_only_goes_up_with_the_volume() {
        let steps: Vec<u8> = (-200..=0)
            .map(|half| fader_percent(f64::from(half) / 2.0))
            .collect();
        assert!(steps.windows(2).all(|pair| pair[0] <= pair[1]));
    }

    #[test]
    fn silence_comes_as_no_decibels_at_all() {
        let silent = serde_json::json!({"inputVolumeMul": 0.0, "inputVolumeDb": null});
        assert_eq!(volume_db(&silent), -100.0);
        let half = serde_json::json!({"inputVolumeMul": 0.5});
        assert!((volume_db(&half) + 6.02).abs() < 0.01);
    }
}
