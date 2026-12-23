//! Start with Windows (Settings): the app's line in this user's own Run list, written
//! with Windows' own `reg.exe`, so nothing needs to be an administrator. And the update
//! check: one plain web request with Windows' own `curl.exe`, only when turned on.
//! Both only on Windows; elsewhere they say so.

/// Where Windows keeps the programs that start when this user signs in.
pub const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

/// The store version's entry in Windows' own list of apps that start at sign-in, as
/// pc/store/AppxManifest.xml names it.
pub const STORE_STARTUP: &str = "StartWithWindows";

#[cfg(windows)]
const NOT_CHANGED: &str =
    "Windows didn't change it. Try again, or use Task Manager › Startup apps.";

/// The store version's switch: someone who turned the app off in Windows' own list is the
/// only one who can turn it on again, there.
pub fn startup_answer(on: bool) -> Result<(), String> {
    on.then_some(()).ok_or_else(|| {
        "Windows has it off. Turn it on in Windows' Settings › Apps › Startup.".to_string()
    })
}

/// The command Windows runs at sign-in: this program, straight to the tray.
pub fn run_line(program: &str) -> String {
    format!("\"{program}\" --tray")
}

/// The website's version when it is newer than this app's, or None. Versions are
/// Semantic Versioning (docs/versions.md): "0.58.0", or a test version before its
/// release, "1.0.0-beta.2", which comes after 1.0.0-beta.1 and before 1.0.0.
pub fn newer(current: &str, latest: &str) -> Option<String> {
    let (now, then) = (order(current)?, order(latest)?);
    (then > now).then(|| latest.trim().trim_start_matches('v').to_string())
}

/// The version to offer (plan 10.1): the newest of all when beta versions are wanted, else
/// the newest stable one (no dash). `newest` and `stable` are the website's two answers;
/// a website that names no stable version offers `newest` only when it has no dash.
pub fn offered(
    current: &str,
    newest: Option<&str>,
    stable: Option<&str>,
    beta: bool,
) -> Option<String> {
    let pick = if beta {
        newest
    } else {
        stable.or(newest.filter(|version| !version.contains('-')))
    };
    newer(current, pick?)
}

/// A version as numbers that sort the way versions do: major, minor, patch, then the
/// test version's place (alpha, beta, rc, then the release last).
fn order(text: &str) -> Option<[u32; 4]> {
    let text = text.trim().trim_start_matches('v');
    let (core, test) = text.split_once('-').unwrap_or((text, ""));
    let parts: Vec<u32> = core
        .split('.')
        .map(|part| part.parse().ok())
        .collect::<Option<_>>()?;
    let [major, minor, patch] = parts[..] else {
        return None;
    };
    let place = if test.is_empty() {
        1000
    } else {
        let (stage, step) = test.split_once('.')?;
        let step: u32 = step.parse().ok().filter(|step| (1..100).contains(step))?;
        step + match stage {
            "alpha" => 0,
            "beta" => 100,
            "rc" => 200,
            _ => return None,
        }
    };
    Some([major, minor, patch, place])
}

/// Windows' network kinds, one a line ("Public", "Private", "DomainAuthenticated"), as
/// `Get-NetConnectionProfile` prints them: whether every network this PC is on is Public,
/// where Windows hides the PC from phones (plan 6.47). None when it said nothing.
pub fn public_only(kinds: &str) -> Option<bool> {
    let found: Vec<&str> = kinds
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if found.is_empty() {
        return None;
    }
    Some(found.iter().all(|kind| kind.eq_ignore_ascii_case("public")))
}

#[cfg(windows)]
mod on_windows {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    use windows::core::HSTRING;
    use windows::ApplicationModel::Activation::ActivationKind;
    use windows::ApplicationModel::{AppInstance, Package, StartupTask, StartupTaskState};

    /// No black window flashes up.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn quiet(program: &str, args: &[&str]) -> std::io::Result<std::process::Output> {
        Command::new(program)
            .args(args)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
    }

    /// Whether this copy came from the Microsoft Store: only then does Windows know it as
    /// a package. The store brings its new versions, and starts it with Windows its own way.
    pub fn from_store() -> bool {
        Package::Current().is_ok()
    }

    /// Whether Windows itself started this copy at sign-in, as the store's version is:
    /// Windows gives it no --tray.
    pub fn started_by_windows() -> bool {
        from_store()
            && AppInstance::GetActivatedEventArgs()
                .and_then(|how| how.Kind())
                .is_ok_and(|kind| kind == ActivationKind::StartupTask)
    }

    /// The store version's own entry in Windows' Settings › Apps › Startup
    /// (pc/store/AppxManifest.xml names it).
    fn store_entry() -> windows::core::Result<StartupTask> {
        StartupTask::GetAsync(&HSTRING::from(super::STORE_STARTUP))?.join()
    }

    fn set_store_entry(on: bool) -> Result<(), String> {
        let unsure = |_| super::NOT_CHANGED.to_string();
        let entry = store_entry().map_err(unsure)?;
        if !on {
            return entry.Disable().map_err(unsure);
        }
        let now = entry
            .RequestEnableAsync()
            .and_then(|asked| asked.join())
            .map_err(unsure)?;
        super::startup_answer(
            now == StartupTaskState::Enabled || now == StartupTaskState::EnabledByPolicy,
        )
    }

    /// Whether the app starts with Windows: its line in the Run list, or the store
    /// version's own entry.
    pub fn starts_with_windows(name: &str) -> bool {
        if from_store() {
            return store_entry()
                .and_then(|entry| entry.State())
                .is_ok_and(|now| {
                    now == StartupTaskState::Enabled || now == StartupTaskState::EnabledByPolicy
                });
        }
        quiet("reg.exe", &["query", super::RUN_KEY, "/v", name])
            .is_ok_and(|out| out.status.success())
    }

    pub fn set_start_with_windows(name: &str, on: bool) -> Result<(), String> {
        if from_store() {
            return set_store_entry(on);
        }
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
            _ => Err(super::NOT_CHANGED.into()),
        }
    }

    /// Whether Windows calls every network this PC is on Public (plan 6.47). Read with
    /// Windows' own PowerShell, which needs no administrator; nothing is changed.
    pub fn network_is_public() -> Option<bool> {
        let out = quiet(
            "powershell.exe",
            &[
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Get-NetConnectionProfile | ForEach-Object { $_.NetworkCategory }",
            ],
        )
        .ok()?;
        super::public_only(&String::from_utf8_lossy(&out.stdout))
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
pub use on_windows::{
    fetch_text, from_store, network_is_public, set_start_with_windows, started_by_windows,
    starts_with_windows,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pc_only_on_public_networks_is_hidden_from_phones() {
        assert_eq!(public_only("Public\r\n"), Some(true));
        assert_eq!(public_only("Public\r\nPrivate\r\n"), Some(false));
        assert_eq!(public_only("DomainAuthenticated"), Some(false));
        assert_eq!(public_only(""), None);
    }

    #[test]
    fn a_start_turned_off_in_windows_says_where_to_turn_it_on() {
        assert_eq!(startup_answer(true), Ok(()));
        assert!(startup_answer(false).unwrap_err().contains("Startup"));
        // The package names the same entry the switch asks Windows for
        let manifest = include_str!("../../store/AppxManifest.xml");
        assert!(manifest.contains(&format!("TaskId=\"{STORE_STARTUP}\"")));
    }

    #[test]
    fn a_beta_is_offered_only_to_who_wants_betas() {
        let (beta, stable) = (Some("1.0.1-beta.2"), Some("1.0.0"));
        // Everyone on an older stable version gets the stable one
        assert_eq!(
            offered("0.76.0", beta, stable, false).as_deref(),
            Some("1.0.0")
        );
        assert_eq!(offered("1.0.0", beta, stable, false), None);
        // Testers get the beta
        assert_eq!(
            offered("1.0.0", beta, stable, true).as_deref(),
            Some("1.0.1-beta.2")
        );
        // No stable version yet: betas only for testers
        assert_eq!(offered("0.76.0", Some("1.0.0-beta.1"), None, false), None);
        assert_eq!(
            offered("0.76.0", Some("1.0.0-beta.1"), None, true).as_deref(),
            Some("1.0.0-beta.1")
        );
        // A website that only names its newest version, when it is a release
        assert_eq!(
            offered("0.76.0", Some("0.77.0"), None, false).as_deref(),
            Some("0.77.0")
        );
        assert_eq!(offered("0.76.0", None, None, true), None);
    }

    #[test]
    fn only_a_newer_version_counts() {
        assert_eq!(newer("0.58.0", "0.59.0").as_deref(), Some("0.59.0"));
        assert_eq!(newer("0.58.0", "0.58.1").as_deref(), Some("0.58.1"));
        assert_eq!(newer("0.58.0", "0.100.0").as_deref(), Some("0.100.0"));
        assert_eq!(newer("0.58.0", "0.58.0"), None);
        assert_eq!(newer("0.58.0", "0.9.0"), None);
        assert_eq!(newer("0.58.0", "<html>"), None);
        // Test versions before a release (docs/versions.md)
        assert_eq!(
            newer("0.76.0", "1.0.0-beta.1").as_deref(),
            Some("1.0.0-beta.1")
        );
        assert_eq!(
            newer("1.0.0-beta.1", "1.0.0-beta.2").as_deref(),
            Some("1.0.0-beta.2")
        );
        assert_eq!(
            newer("1.0.0-beta.9", "1.0.0-rc.1").as_deref(),
            Some("1.0.0-rc.1")
        );
        assert_eq!(newer("1.0.0-rc.1", "1.0.0").as_deref(), Some("1.0.0"));
        assert_eq!(newer("1.0.0", "1.0.0-beta.3"), None);
        assert_eq!(newer("1.0.0-beta.2", "1.0.0-beta.2"), None);
        assert_eq!(newer("1.0.0", "1.0.0-preview.1"), None);
        assert_eq!(
            run_line(r"C:\Apps\deck.exe"),
            "\"C:\\Apps\\deck.exe\" --tray"
        );
    }
}
