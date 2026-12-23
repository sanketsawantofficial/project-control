//! How busy the whole PC is, for the Stats page's Editing, Meetings and This PC tabs: the
//! processor, the graphics card, memory and free space, the same figures Task Manager's
//! Performance tab shows. Numbers only, read from Windows while Stats is open or a phone
//! shows a PC number key; nothing about what is on the screen or in any file.

use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The processor's busy share between two readings of Windows' idle, kernel and user
/// times (kernel time includes idle time), in percent. `None` when no time passed.
pub fn cpu_percent(before: (u64, u64, u64), after: (u64, u64, u64)) -> Option<f64> {
    let idle = after.0.checked_sub(before.0)?;
    let kernel = after.1.checked_sub(before.1)?;
    let user = after.2.checked_sub(before.2)?;
    let total = kernel + user;
    if total == 0 {
        return None;
    }
    Some(((total.saturating_sub(idle)) as f64 * 100.0 / total as f64).clamp(0.0, 100.0))
}

/// The graphics card's busy share from Windows' "GPU Engine" counters, as Task Manager
/// works it out: each engine's use added up over the programs using it, and the busiest
/// engine is the card's figure. An instance is named like
/// "pid_1234_luid_0x0_0xD1F5_phys_0_eng_0_engtype_3D".
pub fn gpu_percent(items: &[(String, f64)]) -> Option<f64> {
    use std::collections::HashMap;
    let mut engines: HashMap<&str, f64> = HashMap::new();
    for (name, value) in items {
        // The engine: everything from "luid_" on, the same for every program using it
        let engine = name.find("luid_").map_or(name.as_str(), |at| &name[at..]);
        *engines.entry(engine).or_default() += value.max(0.0);
    }
    engines
        .values()
        .copied()
        .fold(None, |best: Option<f64>, value| {
            Some(best.map_or(value, |b| b.max(value)))
        })
        .map(|value| value.clamp(0.0, 100.0))
}

/// The whole PC's readings at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Load {
    /// The processor's busy share, percent; `None` on the first reading.
    pub cpu: Option<f64>,
    /// The graphics card's busy share, percent; `None` when Windows doesn't say.
    pub gpu: Option<f64>,
    /// Memory in use and in all, in MB.
    pub memory_used_mb: f64,
    pub memory_total_mb: f64,
    /// Free space on the drive Windows is on, in MB.
    pub free_mb: Option<f64>,
}

#[cfg(windows)]
mod imp {
    use super::{cpu_percent, gpu_percent, Load};
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows::Win32::System::Performance::{
        PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
        PdhOpenQueryW, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY,
        PDH_MORE_DATA,
    };
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows::Win32::System::Threading::GetSystemTimes;

    /// Reads the PC again and again: the processor's figure needs the last reading, and
    /// the graphics card's an open counter query.
    pub struct Meter {
        last: Option<(u64, u64, u64)>,
        gpu: Option<(PDH_HQUERY, PDH_HCOUNTER)>,
    }

    // SAFETY: a counter query belongs to the process, not a thread; the meter is used
    // from one thread at a time (behind the engine's lock).
    unsafe impl Send for Meter {}

    impl Drop for Meter {
        fn drop(&mut self) {
            if let Some((query, _)) = self.gpu.take() {
                // SAFETY: a query this meter opened, closed once.
                unsafe { PdhCloseQuery(query) };
            }
        }
    }

    fn times() -> Option<(u64, u64, u64)> {
        let (mut idle, mut kernel, mut user) = (
            FILETIME::default(),
            FILETIME::default(),
            FILETIME::default(),
        );
        // SAFETY: three FILETIMEs of ours.
        unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).ok()? };
        let ticks = |t: FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
        Some((ticks(idle), ticks(kernel), ticks(user)))
    }

    fn open_gpu() -> Option<(PDH_HQUERY, PDH_HCOUNTER)> {
        let mut query = PDH_HQUERY::default();
        let mut counter = PDH_HCOUNTER::default();
        // SAFETY: handles of ours, filled in by Windows; closed in Drop.
        unsafe {
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) != 0 {
                return None;
            }
            if PdhAddEnglishCounterW(
                query,
                w!("\\GPU Engine(*)\\Utilization Percentage"),
                0,
                &mut counter,
            ) != 0
            {
                PdhCloseQuery(query);
                return None;
            }
            // The first collection only starts the count
            PdhCollectQueryData(query);
        }
        Some((query, counter))
    }

    fn read_gpu(query: PDH_HQUERY, counter: PDH_HCOUNTER) -> Option<f64> {
        // SAFETY: the query and counter are open; the buffer is sized as Windows asks
        // and read only as far as the count it returns.
        unsafe {
            if PdhCollectQueryData(query) != 0 {
                return None;
            }
            let mut size = 0u32;
            let mut count = 0u32;
            let first =
                PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, None);
            if first != PDH_MORE_DATA || size == 0 {
                return None;
            }
            let item = std::mem::size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            let mut buffer: Vec<PDH_FMT_COUNTERVALUE_ITEM_W> =
                vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); (size as usize).div_ceil(item) + 1];
            if PdhGetFormattedCounterArrayW(
                counter,
                PDH_FMT_DOUBLE,
                &mut size,
                &mut count,
                Some(buffer.as_mut_ptr()),
            ) != 0
            {
                return None;
            }
            let items: Vec<(String, f64)> = buffer
                .iter()
                .take(count as usize)
                .filter(|item| item.FmtValue.CStatus == 0)
                .map(|item| {
                    let name = item.szName.to_string().unwrap_or_default();
                    (name, item.FmtValue.Anonymous.doubleValue)
                })
                .collect();
            gpu_percent(&items)
        }
    }

    impl Meter {
        pub fn new() -> Meter {
            Meter {
                last: times(),
                gpu: open_gpu(),
            }
        }

        pub fn read(&mut self) -> Load {
            let now = times();
            let cpu = match (self.last, now) {
                (Some(before), Some(after)) => cpu_percent(before, after),
                _ => None,
            };
            self.last = now;
            let gpu = self
                .gpu
                .and_then(|(query, counter)| read_gpu(query, counter));
            let mut memory = MEMORYSTATUSEX {
                dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
                ..Default::default()
            };
            // SAFETY: a MEMORYSTATUSEX of ours with its length set.
            let (used, total) = if unsafe { GlobalMemoryStatusEx(&mut memory) }.is_ok() {
                let total = memory.ullTotalPhys as f64 / 1_048_576.0;
                let free = memory.ullAvailPhys as f64 / 1_048_576.0;
                ((total - free).max(0.0), total)
            } else {
                (0.0, 0.0)
            };
            let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
            let path: Vec<u16> = format!("{drive}\\").encode_utf16().chain([0]).collect();
            let mut free = 0u64;
            // SAFETY: a nul-ended path and a u64 of ours.
            let free_mb =
                unsafe { GetDiskFreeSpaceExW(PCWSTR(path.as_ptr()), Some(&mut free), None, None) }
                    .is_ok()
                    .then(|| free as f64 / 1_048_576.0);
            Load {
                cpu,
                gpu,
                memory_used_mb: used,
                memory_total_mb: total,
                free_mb,
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Load;

    /// Everywhere but Windows: nothing to read.
    pub struct Meter;

    impl Meter {
        pub fn new() -> Meter {
            Meter
        }

        pub fn read(&mut self) -> Load {
            Load::default()
        }
    }
}

pub use imp::Meter;

impl Default for Meter {
    fn default() -> Self {
        Meter::new()
    }
}

/// Looks this close together share one reading, so a second phone costs nothing.
const SHARED_FOR: Duration = Duration::from_millis(1500);
/// After this long without a look, a figure would be the average of the whole time away
/// (nobody showed the key): the count starts again.
const STALE_AFTER: Duration = Duration::from_secs(10);
/// How long the first look counts for: the processor and the graphics card need two readings.
const FIRST_LOOK: Duration = Duration::from_millis(400);

/// What to do for a look at the figures, by how long ago the last one was.
#[derive(Debug, PartialEq, Eq)]
enum Look {
    Share,
    Read,
    StartAgain,
}

fn look(since: Option<Duration>) -> Look {
    match since {
        Some(since) if since < SHARED_FOR => Look::Share,
        Some(since) if since < STALE_AFTER => Look::Read,
        _ => Look::StartAgain,
    }
}

/// The figures now, for keys that show them: read about every 2 seconds while a phone shows
/// one, and never otherwise. The first look takes 0.4 seconds, so call it off the window's
/// thread.
pub fn now() -> Load {
    static KEPT: Mutex<Option<(Meter, Instant, Load)>> = Mutex::new(None);
    let mut kept = KEPT.lock().unwrap_or_else(|broken| broken.into_inner());
    let what = look(kept.as_ref().map(|(_, at, _)| at.elapsed()));
    if let (Look::Share, Some((_, _, load))) = (&what, kept.as_ref()) {
        return *load;
    }
    let mut meter = match kept.take() {
        Some((meter, _, _)) => meter,
        None => Meter::new(),
    };
    if what == Look::StartAgain {
        meter.read();
        std::thread::sleep(FIRST_LOOK);
    }
    let load = meter.read();
    *kept = Some((meter, Instant::now(), load));
    load
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_is_shared_read_or_started_again_by_how_long_ago_the_last_was() {
        let ago = |ms| look(Some(Duration::from_millis(ms)));
        assert_eq!(ago(200), Look::Share, "a second phone, a moment later");
        assert_eq!(ago(2000), Look::Read);
        assert_eq!(ago(600_000), Look::StartAgain, "the key was away");
        assert_eq!(look(None), Look::StartAgain);
    }
}
