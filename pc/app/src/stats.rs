//! Stats (final design, "Stats: streaming"): is the stream healthy, and if not, why? Every
//! figure here is what OBS said, read every 2 seconds; nothing is guessed, and a cause is
//! named only when the figures show it.

use chrono::{DateTime, Local};

use crate::view::{ObsStats, StreamStats, View};
use crate::words::{clock_time, StatWords};

/// The chart's drawing area, in the same units the page's path is drawn in.
pub const CHART_WIDTH: f64 = 640.0;
pub const CHART_HEIGHT: f64 = 180.0;

/// A report's heading: "22 December 2026, 9:30 PM".
fn day_and_time(now: DateTime<Local>) -> String {
    format!(
        "{}, {}",
        now.format("%-d %B %Y"),
        deck_core::times::of(&now)
    )
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StatsWords {
    /// One line under the heading: where the figures come from, or why some are missing.
    pub note: String,
    /// Frames a second, Bitrate, Dropped frames, Missed by OBS, Skipped by encoder.
    pub cards: Vec<StatWords>,
    /// The sending speed over the last 30 minutes, as path commands in a 640 by 180 box;
    /// empty until there are two readings.
    pub chart: String,
    /// What the chart's top line stands for: "6,500 kbps"; its foot is always 0.
    pub chart_top: String,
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

/// The speed at the chart's top: the next 500 kbps above the fastest reading (the next 50
/// for a slow stream), so the line's top is a number a person can read.
fn chart_top(fastest: u64) -> u64 {
    let step = if fastest >= 1000 { 500 } else { 50 };
    (fastest / step + 1) * step
}

/// The chart's line through the readings, oldest at the left; 8 units stay free above the
/// top line.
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

/// A chart's line (from [`chart`] or the like) for a chart `room` wide: every point keeps
/// its height and moves along.
pub fn widened(path: &str, room: f64) -> String {
    let across = |x: &str| x.parse::<f64>().unwrap_or(0.0) / CHART_WIDTH * room;
    path.split(' ')
        .map(|part| match part.split_at_checked(1) {
            Some((step @ ("M" | "L"), x)) => format!("{step}{:.1}", across(x)),
            _ => part.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Frames a second: what OBS draws now, of what it is set to.
fn fps_card(obs: Option<&ObsStats>, waiting: &str) -> StatWords {
    match obs {
        None => StatWords {
            label: "Frames per second".into(),
            value: "–".into(),
            sub: waiting.into(),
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
    let uses_obs = deck_core::modules::shows(&view.settings, "obs");
    // Why a card has no figure yet
    let waiting = if view.obs.connected {
        "Waiting for OBS"
    } else if uses_obs {
        "OBS is closed"
    } else {
        "Streaming is off"
    };
    let stream: Option<&StreamStats> = if live { view.stream.as_ref() } else { None };
    let mut words = StatsWords {
        note: if !uses_obs && !view.obs.connected {
            "Streaming is off, so OBS's figures don't show. Settings › Modules turns it on.".into()
        } else if !view.obs.connected {
            "OBS is closed. Its figures show here once it's open; nothing is guessed.".into()
        } else if live {
            "From OBS, every 2 seconds, this stream.".into()
        } else {
            "Off air: the bitrate and dropped frames show once you go live.".into()
        },
        ..StatsWords::default()
    };
    let usual_kbps = usual(&view.speeds);

    words.cards.push(fps_card(obs, waiting));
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
                    format!("{}, OBS is slow", percent(part))
                },
                tone: if part < 0.5 { "ok" } else { "warn" },
            }
        }
        None => StatWords {
            label: "Missed by OBS".into(),
            value: "–".into(),
            sub: waiting.into(),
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
            sub: waiting.into(),
            tone: "neutral",
        },
    });

    // The chart, while live: its top is a round number above the fastest reading
    if live && view.speeds.len() >= 2 {
        let fastest = view.speeds.iter().map(|(_, kbps)| *kbps).max().unwrap_or(0);
        words.chart_top = format!("{} kbps", thousands(chart_top(fastest)));
        let top = chart_top(fastest) as f64;
        words.chart = chart(&view.speeds, top);
        if let Some(usual) = usual_kbps {
            let y = CHART_HEIGHT - (usual as f64 / top).min(1.0) * (CHART_HEIGHT - 8.0);
            words.usual = format!("M0 {y:.1} L{CHART_WIDTH:.0} {y:.1}");
            if let Some((began, lasted)) = dip(&view.speeds, usual) {
                words.dip = format!(
                    "{}: the bitrate fell for {}",
                    clock_time(began, now),
                    crate::engine::duration_words(lasted)
                );
            }
        }
        if let Some((first, _)) = view.speeds.first() {
            words.chart_from = clock_time(*first, now);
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
        day_and_time(now)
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

// Editing, Meetings and This PC (final design, "Stats: editing", and the page's tabs):
// the whole PC as Windows reports it. What an editor or a call app never shares (playback,
// the render queue, who's speaking) isn't shown at all: a box that can only say "–" helps
// no one.

/// The page's tabs, in order.
pub const TABS: [&str; 4] = ["Streaming", "Editing", "Meetings", "This PC"];

/// The tabs' charts: the last 10 minutes, in the same box as the bitrate chart.
const LOAD_SPAN: i64 = 10 * 60;

/// Free space under this turns amber (the design: 20 GB).
const LOW_SPACE_MB: f64 = 20.0 * 1024.0;

/// Programs the Editing or Meetings packs work with ("resolve.exe", "zoom.exe").
fn programs_of(pack: &str) -> Vec<&'static str> {
    let mut programs: Vec<&'static str> = deck_core::actions::ACTIONS
        .iter()
        .filter(|action| action.pack == pack)
        .flat_map(|action| action.focus.iter())
        .map(|target| target.split('|').next().unwrap_or(target))
        .collect();
    programs.sort_unstable();
    programs.dedup();
    programs
}

/// The first open program of a pack, in front first: (its name, in front).
fn open_one(view: &View, pack: &str) -> Option<(String, bool)> {
    let programs = programs_of(pack);
    let front = view.front_app.to_lowercase();
    if programs.contains(&front.as_str()) {
        return Some((deck_core::autoswitch::app_name(&front), true));
    }
    view.open_apps
        .iter()
        .map(|program| program.to_lowercase())
        .find(|program| programs.contains(&program.as_str()))
        .map(|program| (deck_core::autoswitch::app_name(&program), false))
}

/// The tab Stats opens on (the design: "Opens on what you're doing now"): Streaming while
/// live, Editing with an editing app open, Meetings with a call app open, else Streaming, or
/// This PC for someone who doesn't stream.
pub fn opens_on(view: &View) -> usize {
    if view.state["live"] == true {
        0
    } else if open_one(view, "editing").is_some() {
        1
    } else if open_one(view, "meetings").is_some() {
        2
    } else if deck_core::modules::shows(&view.settings, "obs") || view.obs.connected {
        0
    } else {
        3
    }
}

/// One of the Editing, Meetings and This PC tabs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PcTabWords {
    /// The line under the tabs: what's open, or that Windows hasn't said yet, and its dot.
    pub line: String,
    pub line_tone: &'static str,
    pub cards: Vec<StatWords>,
    /// The processor and graphics card over the last 10 minutes, as path commands in the
    /// chart's box; each empty until it has two readings.
    pub cpu_chart: String,
    pub gpu_chart: String,
    /// "7:20 PM", when the chart starts.
    pub chart_from: String,
    /// The card beside the chart: its heading and rows; no rows, no card.
    pub side_title: String,
    pub side: Vec<StatWords>,
    pub tip: String,
    pub tip_tone: &'static str,
    pub report: String,
}

/// "14.1" or "16": GB with one decimal, none when it's a whole number.
fn gb(mb: f64) -> String {
    let tenths = (mb / 1024.0 * 10.0).round() as u64;
    if tenths.is_multiple_of(10) {
        format!("{}", tenths / 10)
    } else {
        format!("{}.{}", tenths / 10, tenths % 10)
    }
}

fn processor_card(load: Option<&deck_system::load::Load>, meeting: bool) -> StatWords {
    match load.and_then(|load| load.cpu) {
        Some(cpu) => StatWords {
            label: "Processor".into(),
            value: format!("{}%", cpu.round() as u64),
            sub: match (cpu >= 85.0, meeting) {
                (true, true) => "Busy: video may stutter".into(),
                (true, false) => "Busy".into(),
                (false, true) => "Calls stay smooth".into(),
                (false, false) => "Room to spare".into(),
            },
            tone: if cpu >= 85.0 { "warn" } else { "ok" },
        },
        None => StatWords {
            label: "Processor".into(),
            value: "–".into(),
            sub: "Shows after 2 seconds".into(),
            tone: "neutral",
        },
    }
}

fn graphics_card(load: Option<&deck_system::load::Load>) -> StatWords {
    match load.and_then(|load| load.gpu) {
        Some(gpu) => StatWords {
            label: "Graphics card".into(),
            value: format!("{}%", gpu.round() as u64),
            sub: if gpu >= 90.0 {
                "Nearly flat out".into()
            } else {
                "Room to spare".into()
            },
            tone: if gpu >= 90.0 { "warn" } else { "ok" },
        },
        None => StatWords {
            label: "Graphics card".into(),
            value: "–".into(),
            sub: "Waiting for Windows".into(),
            tone: "neutral",
        },
    }
}

fn memory_card(load: Option<&deck_system::load::Load>) -> StatWords {
    match load.filter(|load| load.memory_total_mb > 0.0) {
        Some(load) => {
            let share = load.memory_used_mb * 100.0 / load.memory_total_mb;
            StatWords {
                label: "Memory".into(),
                // Short enough for five cards across a laptop's window
                value: format!("{} GB", gb(load.memory_used_mb)),
                sub: if share >= 85.0 {
                    format!("Of {} GB, nearly full", gb(load.memory_total_mb))
                } else {
                    format!("Of {} GB", gb(load.memory_total_mb))
                },
                tone: if share >= 85.0 { "warn" } else { "ok" },
            }
        }
        None => StatWords {
            label: "Memory".into(),
            value: "–".into(),
            sub: "Waiting for Windows".into(),
            tone: "neutral",
        },
    }
}

fn space_card(load: Option<&deck_system::load::Load>, editing: bool) -> StatWords {
    match load.and_then(|load| load.free_mb) {
        Some(free) => StatWords {
            label: "Free space".into(),
            value: space(free),
            sub: match (free < LOW_SPACE_MB, editing) {
                (true, true) => "Low: caches and exports need room".into(),
                (true, false) => "Low".into(),
                (false, _) => "On the Windows drive".into(),
            },
            tone: if free < LOW_SPACE_MB { "warn" } else { "ok" },
        },
        None => StatWords {
            label: "Free space".into(),
            value: "–".into(),
            sub: "Waiting for Windows".into(),
            tone: "neutral",
        },
    }
}

fn mic_card(muted: Option<bool>) -> StatWords {
    match muted {
        Some(true) => StatWords {
            label: "Mic in Windows".into(),
            value: "Muted".into(),
            sub: "No app hears you".into(),
            tone: "neutral",
        },
        Some(false) => StatWords {
            label: "Mic in Windows".into(),
            value: "On".into(),
            sub: "Apps can hear you".into(),
            tone: "ok",
        },
        None => StatWords {
            label: "Mic in Windows".into(),
            value: "–".into(),
            sub: "No mic found".into(),
            tone: "neutral",
        },
    }
}

/// A use line over the last 10 minutes, 0 to 100 from the foot to near the top.
fn load_chart(points: &[(i64, f64)], from: i64, to: i64) -> String {
    if points.len() < 2 {
        return String::new();
    }
    let span = (to - from).max(1) as f64;
    let mut path = String::new();
    for (index, (at, value)) in points.iter().enumerate() {
        let x = (at - from) as f64 / span * CHART_WIDTH;
        let y = CHART_HEIGHT - (value / 100.0).clamp(0.0, 1.0) * (CHART_HEIGHT - 8.0);
        path.push_str(&format!(
            "{}{x:.1} {y:.1} ",
            if index == 0 { "M" } else { "L" }
        ));
    }
    path.trim_end().to_string()
}

/// The words of Editing (1), Meetings (2) or This PC (3).
pub fn pc_tab(view: &View, tab: usize, now: DateTime<Local>) -> PcTabWords {
    let load = view.pc_load.as_ref();
    let mut words = PcTabWords::default();
    match tab {
        1 => {
            let open = open_one(view, "editing");
            (words.line, words.line_tone) = match &open {
                Some((name, true)) => (format!("{name} is in front"), "ok"),
                Some((name, false)) => (format!("{name} is open"), "ok"),
                None => (
                    "No editing app is open. The PC's own figures still show.".into(),
                    "neutral",
                ),
            };
            words.cards = vec![
                processor_card(load, false),
                graphics_card(load),
                memory_card(load),
                space_card(load, true),
            ];
        }
        2 => {
            let open = open_one(view, "meetings");
            (words.line, words.line_tone) = match &open {
                Some((name, true)) => (format!("{name} is in front"), "ok"),
                Some((name, false)) => (format!("{name} is open"), "ok"),
                None => (
                    "No call app is open. A call in a web browser can't be told apart.".into(),
                    "neutral",
                ),
            };
            words.cards = vec![
                mic_card(view.windows_mic_muted),
                processor_card(load, true),
                graphics_card(load),
                memory_card(load),
            ];
        }
        _ => {
            (words.line, words.line_tone) = if load.is_some() {
                (
                    "This PC, as Windows reports it, every 2 seconds.".into(),
                    "ok",
                )
            } else {
                ("Reading this PC…".into(), "neutral")
            };
            words.cards = vec![
                processor_card(load, false),
                graphics_card(load),
                memory_card(load),
                space_card(load, false),
            ];
            if let Some(obs) = view.obs_stats.as_ref() {
                words.side_title = "OBS on this PC".into();
                words.side = vec![
                    StatWords {
                        label: "OBS's processor use".into(),
                        value: format!("{}%", obs.cpu.round() as u64),
                        sub: String::new(),
                        tone: if obs.cpu < 80.0 { "ok" } else { "warn" },
                    },
                    StatWords {
                        label: "OBS's memory".into(),
                        value: space(obs.memory_mb),
                        sub: String::new(),
                        tone: "ok",
                    },
                ];
            } else if view.obs.connected || deck_core::modules::shows(&view.settings, "obs") {
                words.side_title = "OBS on this PC".into();
                words.side = vec![StatWords {
                    label: if view.obs.connected {
                        "Shows once OBS answers".into()
                    } else {
                        "OBS is closed".into()
                    },
                    value: String::new(),
                    sub: String::new(),
                    tone: "neutral",
                }];
            }
        }
    }

    // The charts: the last 10 minutes
    if let (Some((first, _, _)), Some((last, _, _))) = (view.loads.first(), view.loads.last()) {
        let from = (*last - LOAD_SPAN).max(*first);
        let cpu: Vec<(i64, f64)> = view
            .loads
            .iter()
            .filter_map(|(at, cpu, _)| cpu.map(|c| (*at, c)))
            .collect();
        let gpu: Vec<(i64, f64)> = view
            .loads
            .iter()
            .filter_map(|(at, _, gpu)| gpu.map(|g| (*at, g)))
            .collect();
        words.cpu_chart = load_chart(&cpu, from, *last);
        words.gpu_chart = load_chart(&gpu, from, *last);
        words.chart_from = clock_time(from, now);
    }

    // One thing to try: the first the figures show
    let warn = |label: &str| {
        words
            .cards
            .iter()
            .any(|card| card.label == label && card.tone == "warn")
    };
    (words.tip, words.tip_tone) = if load.is_none() {
        (
            "Reading this PC. The figures show in a moment.".into(),
            "neutral",
        )
    } else if warn("Memory") {
        (
            if tab == 1 {
                "Memory is nearly full. Closing other apps usually helps playback keep up.".into()
            } else {
                "Memory is nearly full. Closing apps you aren't using gives the rest room.".into()
            },
            "warn",
        )
    } else if warn("Free space") {
        (
            "Space is running low. Clearing the editor's cache or old exports frees room.".into(),
            "warn",
        )
    } else if warn("Processor") {
        (
            if tab == 2 {
                "The processor is busy. Turning off a blurred background in the call eases it."
                    .into()
            } else {
                "The processor is busy. Task Manager shows which app is using it.".into()
            },
            "warn",
        )
    } else if warn("Graphics card") {
        (
            "The graphics card is nearly flat out. A lower preview quality gives it room.".into(),
            "warn",
        )
    } else {
        ("Everything keeps up. Nothing to change.".into(), "ok")
    };

    // Copy a report, from this tab
    let mut lines = vec![
        format!(
            "{} stats, {}, {}",
            deck_core::APP_NAME,
            TABS[tab.min(3)],
            day_and_time(now)
        ),
        words.line.clone(),
    ];
    for card in &words.cards {
        lines.push(format!("{}: {} ({})", card.label, card.value, card.sub));
    }
    for row in &words.side {
        if row.value.is_empty() {
            lines.push(format!("{}: {}", words.side_title, row.label));
        } else {
            lines.push(format!("{}: {}", row.label, row.value));
        }
    }
    lines.push(words.tip.clone());
    words.report = lines.join("\n");
    words
}
