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

/// Windows' own Text size (Settings › Accessibility), in percent: 100 to 225. Windows
/// keeps it in the registry; anything it can't answer counts as 100.
#[cfg(windows)]
pub fn windows_text_size() -> u32 {
    use windows::core::w;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};

    let mut percent: u32 = 100;
    let mut size = std::mem::size_of::<u32>() as u32;
    // SAFETY: one DWORD is written to `percent`, whose size is told; both live on this
    // stack for the call.
    let asked = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Accessibility"),
            w!("TextScaleFactor"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut percent as *mut u32 as *mut core::ffi::c_void),
            Some(&mut size),
        )
    };
    if asked.is_ok() {
        percent.clamp(100, 225)
    } else {
        100
    }
}

/// Not Windows: nothing to ask.
#[cfg(not(windows))]
pub fn windows_text_size() -> u32 {
    100
}

/// Saver on battery (final design): Windows' power status says the PC is unplugged, or
/// its own battery saver is on. `ac_line` 0 is on battery; `flags` 128 is no battery.
pub fn battery_from(ac_line: u8, battery_flags: u8, saver_on: bool) -> bool {
    saver_on || (ac_line == 0 && battery_flags != 128)
}

/// Ask Windows how this PC is powered now. Anything it can't answer counts as plugged in.
#[cfg(windows)]
pub fn on_battery() -> bool {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut status = SYSTEM_POWER_STATUS::default();
    // SAFETY: the struct is ours and lives on this stack for the call, which fills it.
    if unsafe { GetSystemPowerStatus(&mut status) }.is_err() {
        return false;
    }
    battery_from(
        status.ACLineStatus,
        status.BatteryFlag,
        status.SystemStatusFlag == 1,
    )
}

/// Not Windows: always plugged in.
#[cfg(not(windows))]
pub fn on_battery() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_battery_when_unplugged_or_windows_saver_is_on() {
        assert!(battery_from(0, 1, false), "unplugged, battery high");
        assert!(!battery_from(1, 8, false), "plugged in and charging");
        assert!(!battery_from(0, 128, false), "no battery at all");
        assert!(!battery_from(255, 255, false), "Windows can't tell");
        assert!(battery_from(1, 1, true), "Windows' own battery saver");
    }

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
