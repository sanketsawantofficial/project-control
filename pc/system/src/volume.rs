//! One program's volume and mute in Windows' mixer (plan 9.5): the app volume keys.
//! Only the level and the mute switch are read and set; no sound is.

/// The level after a change ("up" or "down" a tenth), kept between 0 and 1.
pub fn next_level(now: f32, change: &str) -> Result<f32, String> {
    let step = match change {
        "up" => 0.1,
        "down" => -0.1,
        _ => return Err(format!("'{change}' isn't up or down")),
    };
    // Round to whole tenths, so 0.33 goes to 0.4, not 0.43
    Ok(((now + step) * 10.0).round().clamp(0.0, 10.0) / 10.0)
}

#[cfg(test)]
mod tests {
    use super::next_level;

    #[test]
    fn a_tenth_at_a_time_between_silent_and_full() {
        assert_eq!(next_level(0.5, "up"), Ok(0.6));
        assert_eq!(next_level(0.33, "up"), Ok(0.4));
        assert_eq!(next_level(0.95, "up"), Ok(1.0));
        assert_eq!(next_level(0.05, "down"), Ok(0.0));
        assert!(next_level(0.5, "loud").is_err());
    }
}

#[cfg(windows)]
pub use on_windows::app_volume;

#[cfg(windows)]
mod on_windows {
    use windows::core::Interface;
    use windows::Win32::Media::Audio::{
        eMultimedia, eRender, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
        ISimpleAudioVolume, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
    };

    const NO: &str = "Windows didn't change the app's volume";

    /// Change every sound `program` plays: "up", "down" or "mute" (on/off). Gives its
    /// level (0 to 100) and mute as Windows reads them back, or `None` when it plays none.
    pub fn app_volume(program: &str, change: &str) -> Result<Option<(u8, bool)>, String> {
        if change != "mute" {
            super::next_level(0.0, change)?; // a wrong change is said before Windows is asked
        }
        let program = program.trim().to_lowercase();
        // SAFETY: COM for this thread, undone below; each call gets plain values.
        unsafe {
            let started = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            let result = (|| {
                let devices: IMMDeviceEnumerator =
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                        .map_err(|_| "Windows didn't list its sound devices".to_string())?;
                let Ok(speaker) = devices.GetDefaultAudioEndpoint(eRender, eMultimedia) else {
                    return Ok(None);
                };
                let manager: IAudioSessionManager2 = speaker
                    .Activate(CLSCTX_ALL, None)
                    .map_err(|_| NO.to_string())?;
                let sessions = manager.GetSessionEnumerator().map_err(|_| NO.to_string())?;
                let mut found: Option<(u8, bool)> = None;
                let mut mute_to: Option<bool> = None;
                for index in 0..sessions.GetCount().map_err(|_| NO.to_string())? {
                    let Ok(session) = sessions.GetSession(index) else {
                        continue;
                    };
                    let Ok(control) = session.cast::<IAudioSessionControl2>() else {
                        continue;
                    };
                    let Ok(pid) = control.GetProcessId() else {
                        continue;
                    };
                    if crate::apps::program_of_process(pid) != program {
                        continue;
                    }
                    let Ok(volume) = session.cast::<ISimpleAudioVolume>() else {
                        continue;
                    };
                    if change == "mute" {
                        // Every sound of the program follows the first one's new state
                        let want = match mute_to {
                            Some(want) => want,
                            None => !volume.GetMute().map_err(|_| NO.to_string())?.as_bool(),
                        };
                        mute_to = Some(want);
                        volume
                            .SetMute(want, std::ptr::null())
                            .map_err(|_| NO.to_string())?;
                    } else {
                        let now = volume.GetMasterVolume().map_err(|_| NO.to_string())?;
                        let level = super::next_level(now, change)?;
                        volume
                            .SetMasterVolume(level, std::ptr::null())
                            .map_err(|_| NO.to_string())?;
                    }
                    if found.is_none() {
                        let level = volume.GetMasterVolume().map_err(|_| NO.to_string())?;
                        let muted = volume.GetMute().map_err(|_| NO.to_string())?.as_bool();
                        found = Some(((level * 100.0).round() as u8, muted));
                    }
                }
                Ok(found)
            })();
            if started {
                CoUninitialize();
            }
            result
        }
    }
}
