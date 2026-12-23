//! The test report (plan 8.14): the numbers behind the speed promises, measured by the
//! apps themselves while the owner streams. Off unless turned on in Settings; it lives in
//! memory on this PC only, and nothing in it ever leaves the PC.
//!
//! What goes in:
//! - each tap's time, from the phone's touch to OBS's answer (the phone times it and sends
//!   the number with its next message; the PC answers a tap only once OBS has);
//! - each Panic's time, from the PC getting it to OBS confirming everything is hidden;
//! - this app's CPU and memory, every 10 seconds;
//! - phone reconnects, Mic Guard warnings, and the warnings dismissed.

/// Every row the report fills, in the words of `spikes/RESULTS.md`'s tables, so the
/// report pastes straight in. A test checks each is there.
pub const TAPS_TIMED: &str = "Taps timed";
pub const TAP_MIDDLE: &str = "Tap to OBS, the middle tap (ms)";
pub const TAP_95: &str = "Tap to OBS, 95 in 100 are faster than this (ms)";
pub const PANIC: &str = "Panic until all hidden, the middle and the slowest (ms)";
pub const CPU: &str = "This app's CPU, the middle and the highest (% of the whole PC)";
pub const MEMORY: &str = "This app's memory, the highest (MB)";
pub const RECONNECTS: &str = "Phone reconnects";
pub const WARNINGS: &str = "Mic Guard warnings";
pub const DISMISSED: &str = "Mic Guard warnings dismissed (I meant it, Pause)";

/// The rows, in order.
pub const ROWS: [&str; 9] = [
    TAPS_TIMED, TAP_MIDDLE, TAP_95, PANIC, CPU, MEMORY, RECONNECTS, WARNINGS, DISMISSED,
];

/// No list grows past this: a long stream keeps its latest numbers.
const KEEP: usize = 10_000;

/// The figures so far.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TestReport {
    /// Milliseconds from a phone's touch to OBS's answer.
    pub taps: Vec<u32>,
    /// Milliseconds from the PC getting Panic to OBS confirming all of it.
    pub panics: Vec<u32>,
    /// This app's share of the whole PC's CPU, in percent, every 10 seconds.
    pub cpu: Vec<f32>,
    /// This app's working set (the memory Task Manager's Details tab shows), in MB.
    pub memory: Vec<u32>,
    pub reconnects: u32,
    pub warnings: u32,
    pub dismissed: u32,
}

fn keep<T>(list: &mut Vec<T>, value: T) {
    if list.len() >= KEEP {
        list.remove(0);
    }
    list.push(value);
}

/// The value at this percentile by nearest rank: sorted, the ⌈p × n ÷ 100⌉-th. On 50
/// taps the 95th is the 48th, the 3rd slowest; on 1 to 100 the middle is 50 and the 95th
/// is 95.
pub fn rank(values: &[u32], percent: u32) -> Option<u32> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let n = sorted.len();
    let at = (percent as usize * n).div_ceil(100).clamp(1, n);
    Some(sorted[at - 1])
}

/// The middle value (half are at or below it), by nearest rank.
pub fn middle(values: &[u32]) -> Option<u32> {
    rank(values, 50)
}

/// This app's CPU between two readings, as Task Manager counts it: the CPU time it used,
/// over the time that passed times the PC's logical processors.
pub fn cpu_percent(cpu_ms: u64, wall_ms: u64, processors: u32) -> f32 {
    if wall_ms == 0 || processors == 0 {
        return 0.0;
    }
    (cpu_ms as f64 * 100.0 / (wall_ms as f64 * processors as f64)) as f32
}

impl TestReport {
    pub fn tap(&mut self, ms: u32) {
        keep(&mut self.taps, ms);
    }

    pub fn panic(&mut self, ms: u32) {
        keep(&mut self.panics, ms);
    }

    pub fn usage(&mut self, cpu: f32, memory_mb: u32) {
        keep(&mut self.cpu, cpu);
        keep(&mut self.memory, memory_mb);
    }

    /// Each row's value in words, in the order of [ROWS]; "none yet" until measured.
    pub fn rows(&self) -> Vec<(&'static str, String)> {
        let ms = |value: Option<u32>| value.map_or("none yet".to_string(), |v| v.to_string());
        let both = |list: &[u32]| match (middle(list), list.iter().max()) {
            (Some(mid), Some(top)) => format!("{mid} and {top}"),
            _ => "none yet".into(),
        };
        // CPU in tenths, so a 0.4% app doesn't read as 0
        let tenths: Vec<u32> = self.cpu.iter().map(|c| (c * 10.0).round() as u32).collect();
        let cpu = match (middle(&tenths), tenths.iter().max()) {
            (Some(mid), Some(top)) => {
                format!("{:.1} and {:.1}", mid as f32 / 10.0, *top as f32 / 10.0)
            }
            _ => "none yet".into(),
        };
        vec![
            (TAPS_TIMED, self.taps.len().to_string()),
            (TAP_MIDDLE, ms(middle(&self.taps))),
            (TAP_95, ms(rank(&self.taps, 95))),
            (PANIC, both(&self.panics)),
            (CPU, cpu),
            (MEMORY, ms(self.memory.iter().max().copied())),
            (RECONNECTS, self.reconnects.to_string()),
            (WARNINGS, self.warnings.to_string()),
            (DISMISSED, self.dismissed.to_string()),
        ]
    }

    /// The report as a table to paste into `spikes/RESULTS.md`, under a line saying where
    /// and when it was made (the app's name and version, and the time).
    pub fn text(&self, made: &str) -> String {
        let mut out = format!("Test report: {made}\n\n| Check | Result |\n| --- | --- |\n");
        for (label, value) in self.rows() {
            out.push_str(&format!("| {label} | {value} |\n"));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_rank_on_known_numbers() {
        let hundred: Vec<u32> = (1..=100).collect();
        assert_eq!(middle(&hundred), Some(50));
        assert_eq!(rank(&hundred, 95), Some(95));
        // 50 taps: the 95th is the 48th, the 3rd slowest, as RESULTS.md's Test 2 asks
        let fifty: Vec<u32> = (1..=50).rev().collect();
        assert_eq!(rank(&fifty, 95), Some(48));
        assert_eq!(middle(&fifty), Some(25));
        assert_eq!(middle(&[]), None);
        assert_eq!(rank(&[7], 95), Some(7));
    }

    #[test]
    fn cpu_counts_every_processor() {
        // 400 ms of CPU in 10 s on a 4-processor PC: 1% of the whole PC
        assert!((cpu_percent(400, 10_000, 4) - 1.0).abs() < 1e-6);
        assert_eq!(cpu_percent(5, 0, 4), 0.0);
    }

    #[test]
    fn the_report_fills_every_row_in_order() {
        let mut report = TestReport::default();
        let empty = report.rows();
        assert_eq!(empty.iter().map(|(l, _)| *l).collect::<Vec<_>>(), ROWS);
        assert_eq!(empty[1].1, "none yet");
        for ms in [120, 80, 95, 300, 101] {
            report.tap(ms);
        }
        report.panic(180);
        report.panic(240);
        report.usage(0.4, 61);
        report.usage(1.2, 64);
        report.usage(0.6, 63);
        report.reconnects = 1;
        report.warnings = 3;
        report.dismissed = 2;
        let rows = report.rows();
        let value = |label: &str| rows.iter().find(|(l, _)| *l == label).unwrap().1.clone();
        assert_eq!(value(TAPS_TIMED), "5");
        assert_eq!(value(TAP_MIDDLE), "101");
        assert_eq!(value(TAP_95), "300");
        assert_eq!(value(PANIC), "180 and 240");
        assert_eq!(value(CPU), "0.6 and 1.2");
        assert_eq!(value(MEMORY), "64");
        let text = report.text("test");
        assert!(
            text.contains("| Tap to OBS, the middle tap (ms) | 101 |"),
            "{text}"
        );
    }

    #[test]
    fn every_row_is_one_of_results_md_rows() {
        let results = include_str!("../../../spikes/RESULTS.md");
        for row in ROWS {
            assert!(
                results.contains(&format!("| {row} | |")),
                "RESULTS.md has no row {row:?}"
            );
        }
    }

    #[test]
    fn a_long_stream_keeps_its_latest_numbers() {
        let mut report = TestReport::default();
        for ms in 0..(KEEP as u32 + 5) {
            report.tap(ms);
        }
        assert_eq!(report.taps.len(), KEEP);
        assert_eq!(report.taps[0], 5);
    }
}
