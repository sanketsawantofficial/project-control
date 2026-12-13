//! This app's own CPU time and memory, for the test report (plan 8.14): the same figures
//! Task Manager's Details tab shows. Read from Windows about this process only.

/// CPU time used so far (ms, kernel and user), the working set (bytes), and the PC's
/// logical processors. `None` if Windows won't say.
#[cfg(windows)]
pub fn own() -> Option<(u64, u64, u32)> {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows::Win32::System::SystemInformation::{GetSystemInfo, SYSTEM_INFO};
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

    let (mut created, mut ended, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    let mut memory = PROCESS_MEMORY_COUNTERS {
        cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    let mut info = SYSTEM_INFO::default();
    // SAFETY: GetCurrentProcess is a pseudo-handle that needs no closing; every pointer is
    // to a local of the size Windows expects (`cb` says the counters' size).
    unsafe {
        let me = GetCurrentProcess();
        GetProcessTimes(me, &mut created, &mut ended, &mut kernel, &mut user).ok()?;
        if !K32GetProcessMemoryInfo(me, &mut memory, memory.cb).as_bool() {
            return None;
        }
        GetSystemInfo(&mut info);
    }
    let ticks =
        |time: FILETIME| (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
    // FILETIME counts 100-nanosecond steps
    let cpu_ms = (ticks(kernel) + ticks(user)) / 10_000;
    Some((
        cpu_ms,
        memory.WorkingSetSize as u64,
        info.dwNumberOfProcessors.max(1),
    ))
}

/// Everywhere but Windows: nothing to read.
#[cfg(not(windows))]
pub fn own() -> Option<(u64, u64, u32)> {
    None
}
