//! Programs with windows: which one is in front, which are open, and bringing one to
//! the front.

/// Of the windows listed front to back as (program, title), the one the first matching
/// target names. A target is "zoom.exe", or "chrome.exe|Meet" for a title with "Meet".
/// Of equal matches the frontmost wins: the one used last.
pub fn best_window(targets: &[&str], windows: &[(String, String)]) -> Option<usize> {
    targets.iter().find_map(|target| {
        windows
            .iter()
            .position(|window| is_named(&[target], window))
    })
}

/// Whether any target names this window, by its program and title.
pub fn is_named(targets: &[&str], (name, title): &(String, String)) -> bool {
    targets.iter().any(|target| {
        let (program, words) = target.split_once('|').unwrap_or((target, ""));
        name.eq_ignore_ascii_case(program)
            && (words.is_empty() || title.to_lowercase().contains(&words.to_lowercase()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn windows() -> Vec<(String, String)> {
        [
            ("chrome.exe", "Inbox - Mail"),
            ("obs64.exe", "OBS 32.0.0"),
            ("chrome.exe", "Meet - Weekly call"),
            ("zoom.exe", "Zoom Meeting"),
        ]
        .iter()
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect()
    }

    #[test]
    fn the_first_target_that_matches_wins() {
        assert_eq!(best_window(&["teams.exe", "zoom.exe"], &windows()), Some(3));
        assert_eq!(best_window(&["Chrome.exe|meet"], &windows()), Some(2));
        assert_eq!(
            best_window(&["chrome.exe"], &windows()),
            Some(0),
            "the frontmost"
        );
        assert!(is_named(&["edge.exe", "CHROME.exe|mail"], &windows()[0]));
        assert!(!is_named(&["chrome.exe|mail"], &windows()[2]));
        assert_eq!(best_window(&["chrome.exe|Teams"], &windows()), None);
        assert_eq!(best_window(&[], &windows()), None);
    }
}

#[cfg(windows)]
pub use on_windows::{focus, front_program, open_programs, program_of_process};

#[cfg(windows)]
mod on_windows {
    use std::path::Path;
    use std::thread::sleep;
    use std::time::Duration;

    use windows::core::{BOOL, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW,
        GetWindowThreadProcessId, IsIconic, IsWindowVisible, SetForegroundWindow, ShowWindow,
        SW_RESTORE,
    };

    /// After a window comes to the front, before its shortcut is pressed.
    const SETTLE: Duration = Duration::from_millis(80);
    const ALT: u32 = 0x12;

    fn program_of(window: HWND) -> String {
        let mut pid = 0u32;
        // SAFETY: a window handle from Windows and a u32 of ours.
        unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
        program_of_process(pid)
    }

    /// A process's program, like "spotify.exe" (lower case), or "" if Windows won't say.
    pub fn program_of_process(pid: u32) -> String {
        // SAFETY: plain numbers; the handle is closed below.
        let Ok(process) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) })
        else {
            return String::new();
        };
        let mut buffer = [0u16; 1024];
        let mut size = buffer.len() as u32;
        // SAFETY: a buffer of ours with its true size.
        let named = unsafe {
            QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_WIN32,
                PWSTR(buffer.as_mut_ptr()),
                &mut size,
            )
        };
        // SAFETY: the handle opened above.
        let _ = unsafe { CloseHandle(process) };
        if named.is_err() {
            return String::new();
        }
        let path = String::from_utf16_lossy(&buffer[..size as usize]);
        Path::new(&path)
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default()
    }

    fn title_of(window: HWND) -> String {
        // SAFETY: a window handle from Windows.
        let length = unsafe { GetWindowTextLengthW(window) };
        if length <= 0 {
            return String::new();
        }
        let mut buffer = vec![0u16; length as usize + 1];
        // SAFETY: a buffer of ours with its true size.
        let copied = unsafe { GetWindowTextW(window, &mut buffer) };
        String::from_utf16_lossy(&buffer[..copied.max(0) as usize])
    }

    extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
        // SAFETY: `list` is the Vec passed to EnumWindows below, alive for its call.
        let list = unsafe { &mut *(list.0 as *mut Vec<HWND>) };
        // SAFETY: a window handle from Windows.
        if unsafe { IsWindowVisible(window) }.as_bool() {
            list.push(window);
        }
        BOOL(1)
    }

    /// Visible windows with a title, front to back, with their program and title.
    fn windows() -> Vec<(HWND, String, String)> {
        let mut list: Vec<HWND> = Vec::new();
        // SAFETY: `collect` only reads `list` during this call.
        let _ = unsafe { EnumWindows(Some(collect), LPARAM(&mut list as *mut _ as isize)) };
        list.into_iter()
            .filter_map(|w| {
                let title = title_of(w);
                (!title.is_empty()).then(|| (w, program_of(w), title))
            })
            .collect()
    }

    /// The program in front, like "obs64.exe", or "".
    pub fn front_program() -> String {
        // SAFETY: no arguments.
        let window = unsafe { GetForegroundWindow() };
        if window.is_invalid() {
            String::new()
        } else {
            program_of(window)
        }
    }

    /// File names of programs with a visible, titled window, sorted.
    pub fn open_programs() -> Vec<String> {
        let mut names: Vec<String> = windows()
            .into_iter()
            .map(|(_, program, _)| program)
            .filter(|p| !p.is_empty())
            .collect();
        names.sort();
        names.dedup();
        names
    }

    /// Bring the best match of `targets` to the front. False if none is open.
    pub fn focus(targets: &[&str]) -> Result<bool, String> {
        let found = windows();
        let listed: Vec<(String, String)> = found
            .iter()
            .map(|(_, p, t)| (p.clone(), t.clone()))
            .collect();
        // The one being used stays: with two browsers open, a browser key works in the one
        // in front, not the first on its list
        // SAFETY: no arguments.
        let front = unsafe { GetForegroundWindow() };
        let in_front = found.iter().position(|(window, _, _)| *window == front);
        if in_front.is_some_and(|at| super::is_named(targets, &listed[at])) {
            return Ok(true);
        }
        let Some(index) = super::best_window(targets, &listed) else {
            return Ok(false);
        };
        let window = found[index].0;
        // SAFETY: window handles from Windows; plain calls.
        unsafe {
            if GetForegroundWindow() == window {
                return Ok(true); // already in front: no Alt tap, which opens a browser's menu
            }
            if IsIconic(window).as_bool() {
                let _ = ShowWindow(window, SW_RESTORE);
            }
        }
        // Windows lets a program take the front only after a key press: a lone Alt tap
        // satisfies that rule, landing on the window being left.
        crate::laptop::press_codes(&[ALT])?;
        // SAFETY: a window handle from Windows.
        let _ = unsafe { SetForegroundWindow(window) };
        for _ in 0..20 {
            // SAFETY: no arguments.
            if unsafe { GetForegroundWindow() } == window {
                sleep(SETTLE);
                return Ok(true);
            }
            sleep(Duration::from_millis(10));
        }
        Err("Windows didn't bring it to the front".into())
    }
}
