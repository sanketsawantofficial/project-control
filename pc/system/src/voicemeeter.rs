//! VoiceMeeter (VB-Audio), through its Remote API: VoicemeeterRemote64.dll, installed
//! with VoiceMeeter in its own folder and free to use (VB-Audio, since March 2021). We
//! never ship the file: the PC's own copy is loaded when a key needs it. Only a
//! channel's mute and gain are read and set; no sound is.

/// "Input 1" → "Strip[0]", "Output 3" → "Bus[2]": VoiceMeeter's names for its channels.
pub fn channel(words: &str) -> Option<String> {
    let (side, number) = words.trim().rsplit_once(' ')?;
    let number: u8 = number.parse().ok().filter(|n| (1..=8).contains(n))?;
    let kind = match side {
        "Input" => "Strip",
        "Output" => "Bus",
        _ => return None,
    };
    Some(format!("{kind}[{}]", number - 1))
}

/// The parameter a change reads and sets: "Strip[0].Mute" or "Strip[0].Gain".
pub fn parameter(channel: &str, change: &str) -> Result<String, String> {
    match change {
        "mute" => Ok(format!("{channel}.Mute")),
        "up" | "down" => Ok(format!("{channel}.Gain")),
        _ => Err(format!("'{change}' isn't mute, up or down")),
    }
}

/// The value after a change: mute flips, gain moves 3 dB between -60 and +12.
pub fn next(change: &str, now: f32) -> f32 {
    match change {
        "mute" => {
            if now >= 0.5 {
                0.0
            } else {
                1.0
            }
        }
        "up" => (now + 3.0).min(12.0),
        _ => (now - 3.0).max(-60.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_parameters_and_changes() {
        assert_eq!(channel("Input 1").as_deref(), Some("Strip[0]"));
        assert_eq!(channel("Output 8").as_deref(), Some("Bus[7]"));
        assert_eq!(channel("Input 9"), None);
        assert_eq!(channel("Strip[0].Mute"), None);
        assert_eq!(parameter("Bus[1]", "up").unwrap(), "Bus[1].Gain");
        assert_eq!(next("mute", 1.0), 0.0);
        assert_eq!(next("mute", 0.0), 1.0);
        assert_eq!(next("up", 11.0), 12.0);
        assert_eq!(next("down", -59.0), -60.0);
    }
}

#[cfg(windows)]
pub use on_windows::{change, look};

#[cfg(windows)]
mod on_windows {
    use std::ffi::CString;
    use std::sync::OnceLock;
    use std::time::Duration;

    use windows::core::{HSTRING, PCSTR};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    type Found = unsafe extern "system" fn() -> isize;
    type Login = unsafe extern "system" fn() -> i32;
    type Dirty = unsafe extern "system" fn() -> i32;
    type Get = unsafe extern "system" fn(*const i8, *mut f32) -> i32;
    type Set = unsafe extern "system" fn(*const i8, f32) -> i32;

    struct Api {
        dirty: Dirty,
        get: Get,
        set: Set,
        /// What VBVMR_Login said: 0 signed in, 1 signed in but VoiceMeeter isn't running.
        login: i32,
    }

    static API: OnceLock<Option<Api>> = OnceLock::new();

    fn load() -> Option<Api> {
        let folders = [
            std::env::var("ProgramFiles(x86)").unwrap_or_default(),
            std::env::var("ProgramFiles").unwrap_or_default(),
        ];
        for folder in folders.iter().filter(|f| !f.is_empty()) {
            let path = format!("{folder}\\VB\\Voicemeeter\\VoicemeeterRemote64.dll");
            // SAFETY: VB-Audio's own file in VoiceMeeter's folder; its functions are
            // looked up by name and given the types of VB-Audio's header.
            unsafe {
                let Ok(module) = LoadLibraryW(&HSTRING::from(path)) else {
                    continue;
                };
                let find = |name: &[u8]| GetProcAddress(module, PCSTR(name.as_ptr()));
                let (Some(login), Some(dirty), Some(get), Some(set)) = (
                    find(b"VBVMR_Login\0"),
                    find(b"VBVMR_IsParametersDirty\0"),
                    find(b"VBVMR_GetParameterFloat\0"),
                    find(b"VBVMR_SetParameterFloat\0"),
                ) else {
                    continue;
                };
                let login = std::mem::transmute::<Found, Login>(login);
                return Some(Api {
                    dirty: std::mem::transmute::<Found, Dirty>(dirty),
                    get: std::mem::transmute::<Found, Get>(get),
                    set: std::mem::transmute::<Found, Set>(set),
                    login: login(),
                });
            }
        }
        None
    }

    fn read(api: &Api, name: &CString) -> Result<f32, String> {
        let mut value = 0f32;
        // SAFETY: a NUL-ended name and a float of ours.
        let done = unsafe {
            (api.dirty)();
            (api.get)(name.as_ptr(), &mut value)
        };
        if done == 0 {
            Ok(value)
        } else {
            Err("VoiceMeeter didn't know that channel".into())
        }
    }

    /// VoiceMeeter, read only (plan 9.8): Input 1's gain in words, or why it can't be
    /// read. None when it isn't installed.
    pub fn look() -> Option<Result<String, String>> {
        let api = API.get_or_init(load).as_ref()?;
        if api.login < 0 {
            return Some(Err("VoiceMeeter didn't let us in".into()));
        }
        let name = CString::new("Strip[0].Gain").ok()?;
        Some(
            read(api, &name)
                .map(|gain| format!("VoiceMeeter is open: Input 1 at {gain:.1} dB"))
                .map_err(|_| "VoiceMeeter isn't open".to_string()),
        )
    }

    /// Change a channel ("Strip[0]") and give its value as VoiceMeeter reads it back.
    pub fn change(channel: &str, change: &str) -> Result<f32, String> {
        let name = super::parameter(channel, change)?;
        let Some(api) = API.get_or_init(load) else {
            return Err("VoiceMeeter isn't installed on this PC".into());
        };
        if api.login < 0 {
            return Err("VoiceMeeter didn't let us in".into());
        }
        let name = CString::new(name).map_err(|_| "That isn't a channel".to_string())?;
        let now = read(api, &name).map_err(|_| "VoiceMeeter isn't open".to_string())?;
        let want = super::next(change, now);
        // SAFETY: a NUL-ended name and a plain float.
        if unsafe { (api.set)(name.as_ptr(), want) } != 0 {
            return Err("VoiceMeeter didn't change it".into());
        }
        // It takes the change a moment later: read until it shows, a short while at most
        let mut after = now;
        for _ in 0..10 {
            std::thread::sleep(Duration::from_millis(20));
            after = read(api, &name)?;
            if (after - want).abs() < 0.01 {
                break;
            }
        }
        Ok(after)
    }
}
