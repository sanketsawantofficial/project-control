//! Whether this PC asks for Light effects (module 74): Windows' own "Animation effects"
//! turned off, or a PC with little memory. Effects Auto follows this; Full and Light
//! are the person's own choice and always win.

/// At or under this much memory, in MB, Auto picks Light (4 GB, the owner's laptop class).
pub const LIGHT_MEMORY_MB: u64 = 4096;

/// The choice itself, from what Windows says: tested on any computer.
pub fn light_from(animations_on: bool, memory_mb: Option<u64>) -> bool {
    !animations_on || memory_mb.is_some_and(|mb| mb <= LIGHT_MEMORY_MB)
}

/// Ask Windows. Anything it can't answer counts as "no reason for Light".
#[cfg(windows)]
pub fn wants_light() -> bool {
    use windows::core::BOOL;
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    };

    let mut animations = BOOL(1);
    // SAFETY: SPI_GETCLIENTAREAANIMATION writes one BOOL to the pointer, which lives
    // on this stack for the call.
    let asked = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut animations as *mut BOOL as *mut core::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    let animations_on = asked.is_err() || animations.as_bool();
    let mut memory = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: the struct is ours, with its size set as the call asks.
    let memory_mb = unsafe { GlobalMemoryStatusEx(&mut memory) }
        .ok()
        .map(|_| memory.ullTotalPhys / (1024 * 1024));
    light_from(animations_on, memory_mb)
}

/// Not Windows: nothing to ask (the tests, and the stand-in builds).
#[cfg(not(windows))]
pub fn wants_light() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_when_windows_animations_are_off_or_memory_is_small() {
        assert!(!light_from(true, Some(8192)));
        assert!(light_from(false, Some(16384)), "Windows' own setting wins");
        assert!(light_from(true, Some(4096)));
        assert!(light_from(true, Some(3500)));
        assert!(
            !light_from(true, None),
            "memory unknown: no reason for Light"
        );
    }
}
