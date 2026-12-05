//! Start with Windows (Settings): the app's line in this user's own Run list, written
//! with Windows' own `reg.exe`, so nothing needs to be an administrator. And the update
//! check: one plain web request with Windows' own `curl.exe`, only when turned on.
//! Both only on Windows; elsewhere they say so.

/// Where Windows keeps the programs that start when this user signs in.
pub const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

/// The command Windows runs at sign-in: this program, straight to the tray.
pub fn run_line(program: &str) -> String {
    format!("\"{program}\" --tray")
}

/// The newer of two versions like "0.58.0", or None when `latest` isn't newer.
pub fn newer(current: &str, latest: &str) -> Option<String> {
    let parts = |text: &str| -> Option<Vec<u32>> {
        text.trim()
            .trim_start_matches('v')
            .split('.')
            .map(|part| part.parse().ok())
            .collect()
    };
    let (now, then) = (parts(current)?, parts(latest)?);
    (then > now).then(|| latest.trim().trim_start_matches('v').to_string())
}

#[cfg(windows)]
mod on_windows {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    /// No black window flashes up.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn quiet(program: &str, args: &[&str]) -> std::io::Result<std::process::Output> {
        Command::new(program)
            .args(args)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
    }

    /// Whether the app's line is in the Run list.
    pub fn starts_with_windows(name: &str) -> bool {
        quiet("reg.exe", &["query", super::RUN_KEY, "/v", name])
            .is_ok_and(|out| out.status.success())
    }

    pub fn set_start_with_windows(name: &str, on: bool) -> Result<(), String> {
        let done = if on {
            let program = std::env::current_exe()
                .map_err(|_| "Windows didn't say where this app is".to_string())?;
            let line = super::run_line(&program.to_string_lossy());
            quiet(
                "reg.exe",
                &[
                    "add",
                    super::RUN_KEY,
                    "/v",
                    name,
                    "/t",
                    "REG_SZ",
                    "/d",
                    &line,
                    "/f",
                ],
            )
        } else {
            quiet("reg.exe", &["delete", super::RUN_KEY, "/v", name, "/f"])
        };
        match done {
            Ok(out) if out.status.success() => Ok(()),
            _ => Err(
                "Windows didn't change it. Try again, or use Task Manager › Startup apps.".into(),
            ),
        }
    }

    /// A small text file from the website (the newest version). Nothing is sent but the
    /// request itself; ten seconds at most.
    pub fn fetch_text(url: &str) -> Option<String> {
        let out = quiet("curl.exe", &["-fsSL", "--max-time", "10", url]).ok()?;
        out.status.success().then(|| {
            String::from_utf8_lossy(&out.stdout)
                .chars()
                .take(4096)
                .collect()
        })
    }
}

#[cfg(windows)]
pub use on_windows::{fetch_text, set_start_with_windows, starts_with_windows};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_newer_version_counts() {
        assert_eq!(newer("0.58.0", "0.59.0").as_deref(), Some("0.59.0"));
        assert_eq!(newer("0.58.0", "0.58.1").as_deref(), Some("0.58.1"));
        assert_eq!(newer("0.58.0", "0.100.0").as_deref(), Some("0.100.0"));
        assert_eq!(newer("0.58.0", "0.58.0"), None);
        assert_eq!(newer("0.58.0", "0.9.0"), None);
        assert_eq!(newer("0.58.0", "<html>"), None);
        assert_eq!(
            run_line(r"C:\Apps\deck.exe"),
            "\"C:\\Apps\\deck.exe\" --tray"
        );
    }
}
