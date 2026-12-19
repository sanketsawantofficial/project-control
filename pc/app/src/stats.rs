//! Stats (final design, "Stats: streaming"): is the stream healthy, and if not, why? Every
//! figure here is what OBS said, read every 2 seconds; nothing is guessed, and a cause is
//! named only when the figures show it.

use chrono::{DateTime, Local};

use crate::view::{ObsStats, StreamStats, View};
use crate::words::{when, StatWords};

/// The chart's drawing area, in the same units the page's path is drawn in.
pub const CHART_WIDTH: f64 = 640.0;
pub const CHART_HEIGHT: f64 = 180.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StatsWords {
    /// One line under the heading: where the figures come from, or why some are missing.
    pub note: String,
    /// Frames a second, Bitrate, Dropped frames, Missed by OBS, Skipped by encoder.
    pub cards: Vec<StatWords>,
    /// The sending speed over the last 30 minutes, as path commands in a 640 by 180 box;
    /// empty until there are two readings.
    pub chart: String,
    /// The usual speed's line, as path commands, or empty.
    pub usual: String,
    /// "7:20 PM", when the chart starts.
    pub chart_from: String,
    /// "7:32 PM: the bitrate fell for 40 s", or empty when it never fell.
    pub dip: String,
    /// What this PC's OBS uses: processor, memory, free space.
    pub pc: Vec<StatWords>,
    /// One tip from these figures, and its dot: "ok" or "warn".
    pub tip: String,
    pub tip_tone: &'static str,
    /// The figures as plain lines, for Copy a report.
    pub report: String,
}

/// A share of a whole in percent, with one decimal: 0.0 when nothing was counted.
fn share(part: u64, whole: u64) -> f64 {
    if whole == 0 {
        0.0
    } else {
        part as f64 * 100.0 / whole as f64
    }
}

/// "0.02%", "1.5%", "0%".
fn percent(value: f64) -> String {
    if value == 0.0 {
        "0%".into()
    } else if value < 0.1 {
        format!("{value:.2}%")
    } else {
        format!("{value:.1}%")
    }
}

/// "6,012" for 6012.
fn thousands(number: u64) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// "212 GB", "850 MB".
fn space(mb: f64) -> String {
    if mb >= 1024.0 {
        format!("{} GB", thousands((mb / 1024.0).round() as u64))
    } else {
        format!("{} MB", mb.round().max(0.0) as u64)
    }
}

/// The middle speed of the readings: what this stream usually sends.
fn usual(speeds: &[(i64, u64)]) -> Option<u64> {
    let mut sorted: Vec<u64> = speeds.iter().map(|(_, kbps)| *kbps).collect();
    if sorted.len() < 3 {
        return None;
    }
    sorted.sort_unstable();
    Some(sorted[sorted.len() / 2])
}

/// The longest stretch where the speed fell under half the usual: when it began and how
/// many seconds it lasted.
fn dip(speeds: &[(i64, u64)], usual: u64) -> Option<(i64, i64)> {
    if usual < 500 {
        return None;
    }
    let low = usual / 2;
    let mut best: Option<(i64, i64)> = None;
    let mut start: Option<i64> = None;
    let mut last_at = 0;
    for (at, kbps) in speeds {
        if *kbps < low {
            start.get_or_insert(*at);
        } else if let Some(began) = start.take() {
            let lasted = (at - began).max(2);
            if best.is_none_or(|(_, longest)| lasted > longest) {
                best = Some((began, lasted));
            }
        }
        last_at = *at;
    }
    if let Some(began) = start {
        let lasted = (last_at - began).max(2);
        if best.is_none_or(|(_, longest)| lasted > longest) {
            best = Some((began, lasted));
        }
    }
    best
}

/// The chart's line through the readings, oldest at the left; the top is a little above
/// the fastest reading, so the usual speed sits near the top as on the design.
fn chart(speeds: &[(i64, u64)], top: f64) -> String {
    let (Some((first, _)), Some((last, _))) = (speeds.first(), speeds.last()) else {
        return String::new();
    };
    if speeds.len() < 2 || top <= 0.0 {
        return String::new();
    }
    let span = (last - first).max(1) as f64;
    let mut path = String::new();
    for (index, (at, kbps)) in speeds.iter().enumerate() {
        let x = (at - first) as f64 / span * CHART_WIDTH;
        let y = CHART_HEIGHT - (*kbps as f64 / top).min(1.0) * (CHART_HEIGHT - 8.0);
        path.push_str(&format!(
            "{}{x:.1} {y:.1} ",
            if index == 0 { "M" } else { "L" }
        ));
    }
    path.trim_end().to_string()
}

/// Frames a second: what OBS draws now, of what it is set to.
fn fps_card(obs: Option<&ObsStats>) -> StatWords {
    match obs {
        None => StatWords {
            label: "Frames per second".into(),
            value: "–".into(),
            sub: "OBS hasn't said".into(),
            tone: "neutral",
        },
        Some(obs) => {
            let now = obs.fps.round() as u64;
            let set = obs.fps_set.round() as u64;
            let steady = set == 0 || now + 1 >= set;
            StatWords {
                label: "Frames per second".into(),
                value: now.to_string(),
                sub: match (set, steady) {
                    (0, _) => "As OBS draws them".into(),
                    (set, true) => format!("Of {set}, steady"),
                    (set, false) => format!("Of {set}, falling behind"),
                },
                tone: if steady { "ok" } else { "warn" },
            }
        }
    }
}

/// The page's words from the view: live figures while live, OBS's own figures off air.
pub fn stats(view: &View, now: DateTime<Local>) -> StatsWords {
    let live = view.state["live"] == true;
    let obs = view.obs_stats.as_ref();
    let stream: Option<&StreamStats> = if live { view.stream.as_ref() } else { None };
    let mut words = StatsWords {
        note: if !view.obs.connected {
            "OBS is closed. Its figures show here once it's open; nothing is guessed.".into()
        } else if live {
            "From OBS, every 2 seconds, this stream.".into()
        } else {
            "Off air: the bitrate and dropped frames show once you go live.".into()
        },
        ..StatsWords::default()
    };
    let usual_kbps = usual(&view.speeds);

    words.cards.push(fps_card(obs));
    words.cards.push(match stream {
        Some(stream) if stream.kbps > 0 || usual_kbps.is_some() => StatWords {
            label: "Bitrate".into(),
            value: format!("{} kbps", thousands(stream.kbps)),
            sub: match usual_kbps {
                Some(usual) if stream.kbps < usual / 2 => {
                    format!("Usually {}, low now", thousands(usual))
                }
                Some(usual) => format!("Usually {}", thousands(usual)),
                None => "Sending".into(),
            },
            tone: match usual_kbps {
                Some(usual) if stream.kbps < usual / 2 => "warn",
                _ if stream.kbps == 0 => "warn",
                _ => "ok",
            },
        },
        _ => StatWords {
            label: "Bitrate".into(),
            value: "–".into(),
            sub: if live {
                "Shows after 2 seconds".into()
            } else {
                "Shows while live".into()
            },
            tone: "neutral",
        },
    });
    words.cards.push(match stream {
        Some(stream) => {
            let part = share(stream.dropped, stream.sent);
            StatWords {
                label: "Dropped frames".into(),
                value: percent(part),
                sub: format!(
                    "{} of {}, network",
                    thousands(stream.dropped),
                    thousands(stream.sent)
                ),
                tone: if part < 1.0 { "ok" } else { "warn" },
            }
        }
        None => StatWords {
            label: "Dropped frames".into(),
            value: "–".into(),
            sub: "Shows while live".into(),
            tone: "neutral",
        },
    });
    words.cards.push(match obs {
        Some(obs) => {
            let part = share(obs.missed, obs.drawn);
            StatWords {
                label: "Missed by OBS".into(),
                value: thousands(obs.missed),
                sub: if part < 0.5 {
                    "Drawing keeps up".into()
                } else {
                    format!("{}, OBS is overloaded", percent(part))
                },
                tone: if part < 0.5 { "ok" } else { "warn" },
            }
        }
        None => StatWords {
            label: "Missed by OBS".into(),
            value: "–".into(),
            sub: "OBS hasn't said".into(),
            tone: "neutral",
        },
    });
    words.cards.push(match obs {
        Some(obs) => {
            let part = share(obs.skipped, obs.encoded);
            StatWords {
                label: "Skipped by encoder".into(),
                value: percent(part),
                sub: if part < 0.05 {
                    "Encoder keeps up".into()
                } else {
                    "Encoder near its limit".into()
                },
                tone: if part < 0.05 { "ok" } else { "warn" },
            }
        }
        None => StatWords {
            label: "Skipped by encoder".into(),
            value: "–".into(),
            sub: "OBS hasn't said".into(),
            tone: "neutral",
        },
    });

    // The chart, while live: its top a fifth above the fastest reading
    if live && view.speeds.len() >= 2 {
        let fastest = view.speeds.iter().map(|(_, kbps)| *kbps).max().unwrap_or(0);
        let top = (fastest as f64 * 1.08).max(1.0);
        words.chart = chart(&view.speeds, top);
        if let Some(usual) = usual_kbps {
            let y = CHART_HEIGHT - (usual as f64 / top).min(1.0) * (CHART_HEIGHT - 8.0);
            words.usual = format!("M0 {y:.1} L{CHART_WIDTH:.0} {y:.1}");
            if let Some((began, lasted)) = dip(&view.speeds, usual) {
                words.dip = format!(
                    "{}: the bitrate fell for {}",
                    when(began, now),
                    crate::engine::duration_words(lasted)
                );
            }
        }
        if let Some((first, _)) = view.speeds.first() {
            words.chart_from = when(*first, now);
        }
    }

    // What OBS uses on this PC: only what OBS itself reports
    if let Some(obs) = obs {
        words.pc.push(StatWords {
            label: "OBS's processor use".into(),
            value: format!("{}%", obs.cpu.round() as u64),
            sub: String::new(),
            tone: if obs.cpu < 80.0 { "ok" } else { "warn" },
        });
        words.pc.push(StatWords {
            label: "OBS's memory".into(),
            value: space(obs.memory_mb),
            sub: String::new(),
            tone: "ok",
        });
        if let Some(free) = obs.disk_free_mb {
            words.pc.push(StatWords {
                label: "Free space for recordings".into(),
                value: space(free),
                sub: String::new(),
                tone: if free >= 10.0 * 1024.0 { "ok" } else { "warn" },
            });
        }
    }

    // One tip: the first thing the figures show, or that all is well
    let warn = |label: &str| {
        words
            .cards
            .iter()
            .any(|card| card.label == label && card.tone == "warn")
    };
    (words.tip, words.tip_tone) = if !view.obs.connected {
        ("Open OBS to see its figures.".into(), "warn")
    } else if warn("Dropped frames") || warn("Bitrate") {
        (
            "Frames are being lost on the way out. A wired connection, or a lower bitrate in OBS, gives the stream room."
                .into(),
            "warn",
        )
    } else if warn("Skipped by encoder") {
        (
            "The encoder is close to its limit. A faster preset in OBS gives it room.".into(),
            "warn",
        )
    } else if warn("Missed by OBS") || warn("Frames per second") {
        (
            "OBS can't draw every frame in time. Fewer sources, or a game capped below its limit, helps."
                .into(),
            "warn",
        )
    } else if obs.is_some() {
        ("Everything keeps up. Nothing to change.".into(), "ok")
    } else {
        ("Waiting for OBS's figures.".into(), "neutral")
    };

    // Copy a report: what the page shows, in lines a person can paste anywhere
    let mut lines = vec![format!(
        "{} stats, {}",
        deck_core::APP_NAME,
        now.format("%-d %B %Y, %-I:%M %p")
    )];
    for card in words.cards.iter().chain(words.pc.iter()) {
        if card.sub.is_empty() {
            lines.push(format!("{}: {}", card.label, card.value));
        } else {
            lines.push(format!("{}: {} ({})", card.label, card.value, card.sub));
        }
    }
    if !words.dip.is_empty() {
        lines.push(words.dip.clone());
    }
    lines.push(words.tip.clone());
    words.report = lines.join("\n");
    words
}
