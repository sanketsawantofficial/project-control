//! Windows' Efficiency mode for this app while it rests: the green leaf in Task Manager.
//! Two things make it (Microsoft: "reduces process base priority to low" and "sets QoS mode
//! to EcoQoS"): the lowest priority class, and power throttling of the running speed. Both
//! slow the app down when the PC is busy, so they are only for when nothing waits on it
//! (`deck_app::rest` decides that).

/// Rest, or work as usual again. False when Windows refused; the app carries on either way.
#[cfg(windows)]
pub fn set(resting: bool) -> bool {
    use windows::Win32::System::Threading::{
        GetCurrentProcess, ProcessPowerThrottling, SetPriorityClass, SetProcessInformation,
        IDLE_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_STATE,
    };
    let speed = PROCESS_POWER_THROTTLING_EXECUTION_SPEED;
    // Awake, Windows decides by itself again (both masks 0), as if the app never asked
    let state = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: if resting { speed } else { 0 },
        StateMask: if resting { speed } else { 0 },
    };
    let class = if resting {
        IDLE_PRIORITY_CLASS
    } else {
        NORMAL_PRIORITY_CLASS
    };
    // SAFETY: GetCurrentProcess is a pseudo-handle that needs no closing; `state` is a local
    // of the size given.
    unsafe {
        let me = GetCurrentProcess();
        let priority = SetPriorityClass(me, class).is_ok();
        let throttled = SetProcessInformation(
            me,
            ProcessPowerThrottling,
            std::ptr::from_ref(&state).cast(),
            std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
        )
        .is_ok();
        priority && throttled
    }
}

/// Everywhere but Windows: nothing to set.
#[cfg(not(windows))]
pub fn set(_resting: bool) -> bool {
    false
}

/// Whether this app has the lowest priority class now, as Windows says (for the tests).
#[cfg(windows)]
pub fn is_resting() -> bool {
    use windows::Win32::System::Threading::{
        GetCurrentProcess, GetPriorityClass, IDLE_PRIORITY_CLASS,
    };
    // SAFETY: a pseudo-handle, and a call that only reads.
    unsafe { GetPriorityClass(GetCurrentProcess()) == IDLE_PRIORITY_CLASS.0 }
}
