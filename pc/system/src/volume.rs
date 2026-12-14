//! One program's volume and mute in Windows' mixer (plan 9.5): the app volume keys; and
//! Windows' own volume, for the slider keys (plan 9.13). Only the level and the mute
//! switch are read and set; no sound is.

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

/// The level a change asks for, from the level now: "up" or "down" a tenth, "set:45"
/// for 45 %, or None for "read" (and "mute", which changes only the mute switch).
pub fn level_for(now: f32, change: &str) -> Result<Option<f32>, String> {
    match change {
        "read" | "mute" => Ok(None),
        "up" | "down" => next_level(now, change).map(Some),
        _ => match change
            .strip_prefix("set:")
            .and_then(|n| n.parse::<u8>().ok())
        {
            Some(percent) if percent <= 100 => Ok(Some(f32::from(percent) / 100.0)),
            _ => Err(format!(
                "'{change}' isn't up, down, read or set:0 to set:100"
            )),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{level_for, next_level};

    #[test]
    fn a_slider_sets_the_level_it_shows() {
        assert_eq!(level_for(0.3, "set:45"), Ok(Some(0.45)));
        assert_eq!(level_for(0.3, "set:0"), Ok(Some(0.0)));
        assert_eq!(level_for(0.3, "set:100"), Ok(Some(1.0)));
        assert_eq!(level_for(0.3, "read"), Ok(None));
        assert_eq!(level_for(0.3, "mute"), Ok(None));
        assert_eq!(level_for(0.3, "up"), Ok(Some(0.4)));
        assert!(level_for(0.3, "set:101").is_err());
        assert!(level_for(0.3, "set:loud").is_err());
    }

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
pub use on_windows::{app_volume, windows_volume};

#[cfg(windows)]
mod on_windows {
    use windows::core::Interface;
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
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
        super::level_for(0.0, change)?; // a wrong change is said before Windows is asked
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
                        if let Some(level) = super::level_for(now, change)? {
                            volume
                                .SetMasterVolume(level, std::ptr::null())
                                .map_err(|_| NO.to_string())?;
                        }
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

    const NO_PC: &str = "Windows didn't change its volume";

    /// Windows' own volume, the speakers in use (plan 9.13): "up", "down", "set:45",
    /// "mute" on/off or "read". Gives the level (0 to 100) and mute as Windows reads them
    /// back, or `None` when the PC has no speakers.
    pub fn windows_volume(change: &str) -> Result<Option<(u8, bool)>, String> {
        super::level_for(0.0, change)?;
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
                let volume: IAudioEndpointVolume = speaker
                    .Activate(CLSCTX_ALL, None)
                    .map_err(|_| NO_PC.to_string())?;
                if change == "mute" {
                    let muted = volume.GetMute().map_err(|_| NO_PC.to_string())?.as_bool();
                    volume
                        .SetMute(!muted, std::ptr::null())
                        .map_err(|_| NO_PC.to_string())?;
                } else {
                    let now = volume
                        .GetMasterVolumeLevelScalar()
                        .map_err(|_| NO_PC.to_string())?;
                    if let Some(level) = super::level_for(now, change)? {
                        volume
                            .SetMasterVolumeLevelScalar(level, std::ptr::null())
                            .map_err(|_| NO_PC.to_string())?;
                    }
                }
                let level = volume
                    .GetMasterVolumeLevelScalar()
                    .map_err(|_| NO_PC.to_string())?;
                let muted = volume.GetMute().map_err(|_| NO_PC.to_string())?.as_bool();
                Ok(Some(((level * 100.0).round() as u8, muted)))
            })();
            if started {
                CoUninitialize();
            }
            result
        }
    }
}
