//! Windows' own mute for the default microphone, which every app hears: the "mute the mic
//! everywhere" key, as the current app does it (`project_control/system/win/mic.py`).
//! Only the mute switch is read and set; no sound is.

/// What a change asks for, given whether the mic is muted now.
pub fn wanted(change: &str, muted_now: bool) -> Result<bool, String> {
    match change {
        "toggle" => Ok(!muted_now),
        "mute" => Ok(true),
        "unmute" => Ok(false),
        _ => Err(format!("'{change}' isn't mute, unmute or toggle")),
    }
}

#[cfg(test)]
mod tests {
    use super::wanted;

    #[test]
    fn each_change() {
        assert_eq!(wanted("toggle", true), Ok(false));
        assert_eq!(wanted("toggle", false), Ok(true));
        assert_eq!(wanted("mute", true), Ok(true));
        assert_eq!(wanted("unmute", true), Ok(false));
        assert!(wanted("louder", true).is_err());
    }
}

#[cfg(windows)]
pub use on_windows::{level, microphone, muted};

#[cfg(windows)]
mod on_windows {
    use windows::Win32::Media::Audio::Endpoints::{IAudioEndpointVolume, IAudioMeterInformation};
    use windows::Win32::Media::Audio::{
        eCapture, eMultimedia, IMMDeviceEnumerator, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
    };

    /// Mute, unmute or flip the default microphone. Gives whether it is muted now, as
    /// Windows reads it back, or `None` when this PC has no microphone.
    pub fn microphone(change: &str) -> Result<Option<bool>, String> {
        super::wanted(change, false)?; // a wrong change is said before Windows is asked
                                       // SAFETY: COM for this thread, undone below; each call gets plain values.
        unsafe {
            let started = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            let result = (|| {
                let devices: IMMDeviceEnumerator =
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                        .map_err(|_| "Windows didn't list its sound devices".to_string())?;
                let Ok(mic) = devices.GetDefaultAudioEndpoint(eCapture, eMultimedia) else {
                    return Ok(None);
                };
                let volume: IAudioEndpointVolume = mic
                    .Activate(CLSCTX_ALL, None)
                    .map_err(|_| "Windows didn't change the microphone".to_string())?;
                let now = volume
                    .GetMute()
                    .map_err(|_| "Windows didn't change the microphone".to_string())?
                    .as_bool();
                let want = super::wanted(change, now)?;
                if want != now {
                    volume
                        .SetMute(want, std::ptr::null())
                        .map_err(|_| "Windows didn't change the microphone".to_string())?;
                }
                let after = volume
                    .GetMute()
                    .map_err(|_| "Windows didn't change the microphone".to_string())?;
                Ok(Some(after.as_bool()))
            })();
            if started {
                CoUninitialize();
            }
            result
        }
    }

    /// Whether Windows has the default microphone muted; `None` when there is no mic.
    pub fn muted() -> Option<bool> {
        // SAFETY: COM for this thread, undone below; each call gets plain values.
        unsafe {
            let started = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            let read = (|| {
                let devices: IMMDeviceEnumerator =
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
                let mic = devices
                    .GetDefaultAudioEndpoint(eCapture, eMultimedia)
                    .ok()?;
                let volume: IAudioEndpointVolume = mic.Activate(CLSCTX_ALL, None).ok()?;
                volume.GetMute().ok().map(|muted| muted.as_bool())
            })();
            if started {
                CoUninitialize();
            }
            read
        }
    }

    /// The default microphone's loudness right now, 0 (silence) to 1, as Windows' own
    /// meter reads it: a number only, nothing is recorded. `None` when there is no mic.
    /// Windows' meter moves only while some app has the mic open (OBS, a call).
    pub fn level() -> Option<f64> {
        // SAFETY: COM for this thread, undone below; each call gets plain values.
        unsafe {
            let started = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            let read = (|| {
                let devices: IMMDeviceEnumerator =
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
                let mic = devices
                    .GetDefaultAudioEndpoint(eCapture, eMultimedia)
                    .ok()?;
                let meter: IAudioMeterInformation = mic.Activate(CLSCTX_ALL, None).ok()?;
                meter.GetPeakValue().ok().map(f64::from)
            })();
            if started {
                CoUninitialize();
            }
            read
        }
    }
}
