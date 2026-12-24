//! Where the PC app keeps its files, and how it reads and writes the deck file: a
//! missing file gives a fresh deck, a broken one is moved aside and never lost, and a
//! save swaps in a whole new file, so a crash mid-save never leaves half a deck.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::deck::{self, Settings, SettingsError};

/// The folder both apps share, named in product.toml (DATA_FOLDER).
pub const DATA_FOLDER: &str = env!("DECK_DATA_FOLDER");
/// The PC app's own files go in this folder inside it.
pub const APP_FOLDER: &str = "pc";
/// The deck file's name.
pub const DECK_FILE: &str = "deck.json";

/// The shared folder: `%APPDATA%\<DATA_FOLDER>` on Windows, `~/.config/<DATA_FOLDER>`
/// elsewhere.
pub fn shared_folder() -> PathBuf {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home().join("AppData").join("Roaming"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home().join(".config"))
    };
    base.join(DATA_FOLDER)
}

/// The PC app's own folder.
pub fn app_folder() -> PathBuf {
    shared_folder().join(APP_FOLDER)
}

fn home() -> PathBuf {
    let home = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(home)
        .map(PathBuf::from)
        .unwrap_or_default()
}

/// What reading the deck file found.
#[derive(Debug)]
pub struct Loaded {
    pub settings: Settings,
    /// Plain words for the person, shown once, if something went wrong.
    pub problem: Option<String>,
    /// Where a broken file was moved.
    pub backup: Option<PathBuf>,
}

/// Why the deck file can't be read.
#[derive(Debug)]
pub enum LoadError {
    /// A newer version of the app wrote it. It is left alone, so going back to an older
    /// version loses nothing.
    TooNew,
    /// The disk said no.
    Io(io::Error),
}

/// Read the deck file. A missing file gives a fresh deck; an older or id-less file is
/// read, kept as a backup, and saved again in today's shape.
pub fn load(path: &Path) -> Result<Loaded, LoadError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(Loaded {
                settings: Settings::default(),
                problem: None,
                backup: None,
            })
        }
        Err(error) => return Err(LoadError::Io(error)),
    };
    match read(&bytes) {
        Ok((parsed, version)) => {
            if parsed.changed {
                if version < deck::VERSION {
                    // Keep the old file as it was, then write the new shape
                    let backup = free_name(path, &format!("v{version}-backup"));
                    fs::write(&backup, &bytes).map_err(LoadError::Io)?;
                }
                save(path, &parsed.settings).map_err(LoadError::Io)?;
            }
            Ok(Loaded {
                settings: parsed.settings,
                problem: None,
                backup: None,
            })
        }
        Err(error) if error.too_new => Err(LoadError::TooNew),
        Err(error) => {
            let backup = free_name(path, &format!("broken-{}", timestamp()));
            fs::rename(path, &backup).map_err(LoadError::Io)?;
            let name = backup.file_name().unwrap_or_default().to_string_lossy();
            let detail: Vec<&str> = error.problems.iter().take(3).map(String::as_str).collect();
            let problem = format!(
                "Your deck file couldn't be read, so a fresh deck was started. The old file is saved as {name}. {}",
                detail.join("; ")
            );
            Ok(Loaded {
                settings: Settings::default(),
                problem: Some(problem.trim().to_string()),
                backup: Some(backup),
            })
        }
    }
}

/// Read a deck file's bytes: its settings and the version it was written in.
pub fn read(bytes: &[u8]) -> Result<(deck::Parsed, u64), SettingsError> {
    // Notepad may add a byte-order mark
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let data: Value = serde_json::from_slice(bytes).map_err(|_| SettingsError {
        problems: vec!["The settings file isn't JSON.".into()],
        too_new: false,
    })?;
    let version = data.get("version").and_then(Value::as_u64).unwrap_or(0);
    Ok((deck::parse(&data)?, version))
}

/// Write the settings, swapping in a whole new file.
pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    let mut text = serde_json::to_string_pretty(&settings.to_json()).map_err(io::Error::other)?;
    text.push('\n');
    write_whole_file(path, text.as_bytes())
}

/// How often a file that something else holds is tried, and the wait before each next try:
/// about half a second in all.
const SWAP_TRIES: u32 = 6;

/// Put `temporary` in the place of `path`. On Windows a virus scanner, a sync app or a
/// preview may hold the old file for a moment: that passes, so it is tried again.
fn swap_in(temporary: &Path, path: &Path) -> io::Result<()> {
    let mut wait = std::time::Duration::from_millis(15);
    for _ in 1..SWAP_TRIES {
        match fs::rename(temporary, path) {
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied || held(&error) => {
                std::thread::sleep(wait);
                wait *= 2;
            }
            done => return done,
        }
    }
    fs::rename(temporary, path)
}

/// Windows' "another process is using this file".
fn held(error: &io::Error) -> bool {
    cfg!(windows) && matches!(error.raw_os_error(), Some(32 | 33))
}

/// Write a file all at once: to a temporary file beside it, then renamed over it. Each write
/// has a temporary file of its own, so the window and a phone saving at the same moment
/// never write into each other's.
pub fn write_whole_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    static WRITES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let number = WRITES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let temporary = path.with_extension(format!("{}-{number}.tmp", std::process::id()));
    let written = (|| {
        let mut file = fs::File::create(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()
    })();
    if let Err(error) = written.and_then(|_| swap_in(&temporary, path)) {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }
    Ok(())
}

/// How many automatic backups are kept (one a day, the newest two; owner, 12 Dec, plan 6.75a).
pub const AUTO_BACKUPS: usize = 2;

/// The backups folder beside the deck file.
pub fn backup_folder(deck_path: &Path) -> PathBuf {
    deck_path.with_file_name("backups")
}

/// A copy of the decks and settings, as they are now. `auto`: the day's automatic one;
/// only the newest [`AUTO_BACKUPS`] of those are kept. Made by hand: kept until removed.
pub fn back_up(deck_path: &Path, settings: &Settings, auto: bool) -> io::Result<PathBuf> {
    let folder = backup_folder(deck_path);
    let kind = if auto { "auto" } else { "kept" };
    let path = free_name(
        &folder.join("deck.json"),
        &format!("{}-{kind}", timestamp()),
    );
    save(&path, settings)?;
    if auto {
        let mut autos: Vec<PathBuf> = backups(deck_path)
            .into_iter()
            .filter(|b| b.auto)
            .map(|b| b.path)
            .collect();
        for old in autos.drain(AUTO_BACKUPS.min(autos.len())..) {
            let _ = fs::remove_file(old);
        }
    }
    Ok(path)
}

/// One backup file.
#[derive(Debug, Clone, PartialEq)]
pub struct Backup {
    pub path: PathBuf,
    /// "4 Dec 2026, 21:30", on this PC's clock
    pub when: String,
    pub auto: bool,
    /// Kept before an update to this version (plan 10.4).
    pub before: Option<String>,
}

/// When a backup was made, on this PC's own clock: the file's name keeps UTC, which sorts
/// right when the clocks change.
fn backup_time(stamp: &str) -> Option<String> {
    let made = chrono::NaiveDateTime::parse_from_str(stamp, "%Y%m%d%H%M%S").ok()?;
    let here = made.and_utc().with_timezone(&chrono::Local);
    Some(here.format("%-d %b %Y, %H:%M").to_string())
}

/// Every backup, newest first.
pub fn backups(deck_path: &Path) -> Vec<Backup> {
    let Ok(entries) = fs::read_dir(backup_folder(deck_path)) else {
        return Vec::new();
    };
    let mut found: Vec<Backup> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            let stamp = name.strip_prefix("deck.")?.strip_suffix(".json")?;
            let (date, rest) = stamp.split_once('-')?;
            let (time, kind) = rest.split_once('-')?;
            if date.len() != 8
                || time.len() != 6
                || !(kind.starts_with("auto") || kind.starts_with("kept"))
            {
                return None;
            }
            Some(Backup {
                when: backup_time(&format!("{date}{time}"))?,
                auto: kind.starts_with("auto"),
                before: kind.strip_prefix(UPDATE_TAG).map(str::to_string),
                path: entry.path(),
            })
        })
        .collect();
    found.sort_by(|a, b| b.path.cmp(&a.path));
    found
}

/// Deletes one backup, automatic or made by hand (plan 6.75a). Only a file in the backups
/// folder that reads as a backup can go.
pub fn remove_backup(deck_path: &Path, path: &Path) -> io::Result<()> {
    if !backups(deck_path).iter().any(|backup| backup.path == path) {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "That backup isn't there",
        ));
    }
    fs::remove_file(path)
}

/// The file that says which version last opened the deck.
pub const LAST_VERSION_FILE: &str = "last-version.txt";
const UPDATE_TAG: &str = "kept-update-";

/// Settings kept safe across updates (plan 10.4): the first time a new version starts, the
/// deck file is copied as it is, byte for byte, into the backups, named after the new
/// version, before anything can be saved over it. Kept until removed, like a backup made
/// by hand. Gives the copy's path when one was made.
pub fn keep_before_update(deck_path: &Path, version: &str) -> Option<PathBuf> {
    let marker = deck_path.with_file_name(LAST_VERSION_FILE);
    let last = fs::read_to_string(&marker).ok();
    if last.as_deref().map(str::trim) == Some(version) {
        return None;
    }
    let mut kept = None;
    if deck_path.is_file() {
        let safe: String = version
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'))
            .collect();
        let path = free_name(
            &backup_folder(deck_path).join("deck.json"),
            &format!("{}-{UPDATE_TAG}{safe}", timestamp()),
        );
        let copied = path
            .parent()
            .map(fs::create_dir_all)
            .unwrap_or(Ok(()))
            .and_then(|()| fs::copy(deck_path, &path));
        if copied.is_err() {
            // Try again next start, rather than mark this version as seen without a copy
            return None;
        }
        kept = Some(path);
    }
    let _ = write_whole_file(&marker, version.as_bytes());
    kept
}

/// Whether today (UTC) has no automatic backup yet.
pub fn wants_daily_backup(deck_path: &Path) -> bool {
    let today = &timestamp()[..8];
    !backups(deck_path)
        .iter()
        .any(|b| b.auto && b.path.to_string_lossy().contains(&format!("deck.{today}-")))
}

/// The decks and settings in a backup.
pub fn read_backup(path: &Path) -> Result<Settings, String> {
    let bytes = fs::read(path).map_err(|error| format!("Couldn't read that backup: {error}"))?;
    let (parsed, _) = read(&bytes)
        .map_err(|error| format!("That backup can't be read: {}", error.problems.join(" ")))?;
    Ok(parsed.settings)
}

/// `deck.json` becomes `deck.<tag>.json`, or `deck.<tag>-2.json` if that is taken.
pub(crate) fn free_name(path: &Path, tag: &str) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let suffix = path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let mut candidate = path.with_file_name(format!("{stem}.{tag}{suffix}"));
    let mut number = 2;
    while candidate.exists() {
        candidate = path.with_file_name(format!("{stem}.{tag}-{number}{suffix}"));
        number += 1;
    }
    candidate
}

/// The time now, as 20261127-213045 (UTC), for a file name.
pub(crate) fn timestamp() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    let (year, month, day) = civil_date(days as i64);
    format!(
        "{year:04}{month:02}{day:02}-{:02}{:02}{:02}",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

/// The calendar date `days` after 1970-01-01 (Howard Hinnant's days-to-civil).
fn civil_date(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_come_out_right() {
        assert_eq!(civil_date(0), (1970, 1, 1));
        assert_eq!(civil_date(20_784), (2026, 11, 27));
        assert_eq!(civil_date(11_016), (2000, 2, 29));
    }

    #[test]
    fn a_new_version_keeps_the_deck_as_it_was_once() {
        let folder = std::env::temp_dir().join(format!("deck-update-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let deck = folder.join(DECK_FILE);

        // A fresh install has nothing to keep
        assert_eq!(keep_before_update(&deck, "1.0.0-beta.1"), None);
        assert!(backups(&deck).is_empty());

        // The same version again: nothing
        fs::write(&deck, b"{\"version\": 3, \"old\": true}").unwrap();
        assert_eq!(keep_before_update(&deck, "1.0.0-beta.1"), None);

        // A new version: the file as it was, byte for byte, kept and named
        let kept = keep_before_update(&deck, "1.0.0-beta.2").unwrap();
        assert_eq!(fs::read(&kept).unwrap(), fs::read(&deck).unwrap());
        let listed = backups(&deck);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].before.as_deref(), Some("1.0.0-beta.2"));
        assert!(!listed[0].auto);
        assert_eq!(keep_before_update(&deck, "1.0.0-beta.2"), None);

        // An app from before this marker existed counts as an update too
        fs::remove_file(folder.join(LAST_VERSION_FILE)).unwrap();
        assert!(keep_before_update(&deck, "1.0.0-beta.2").is_some());
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn two_saves_at_once_never_mix() {
        let folder = std::env::temp_dir().join(format!("deck-at-once-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let deck = folder.join(DECK_FILE);
        std::thread::scope(|scope| {
            for letter in b"abcdefgh" {
                let deck = &deck;
                scope.spawn(move || {
                    for _ in 0..20 {
                        write_whole_file(deck, &vec![*letter; 20_000]).unwrap();
                    }
                });
            }
        });
        let kept = fs::read(&deck).unwrap();
        assert_eq!(kept.len(), 20_000);
        assert!(kept.iter().all(|byte| *byte == kept[0]), "two saves mixed");
        assert_eq!(
            fs::read_dir(&folder).unwrap().count(),
            1,
            "a temporary file stayed"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// A virus scanner or a sync app holding the file for a moment doesn't lose the change.
    #[cfg(windows)]
    #[test]
    fn a_file_held_for_a_moment_is_still_saved() {
        use std::os::windows::fs::OpenOptionsExt;
        let folder = std::env::temp_dir().join(format!("deck-held-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let deck = folder.join(DECK_FILE);
        write_whole_file(&deck, b"old").unwrap();
        let held = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&deck)
            .unwrap();
        let letting_go = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(120));
            drop(held);
        });
        write_whole_file(&deck, b"new").unwrap();
        letting_go.join().unwrap();
        assert_eq!(fs::read(&deck).unwrap(), b"new");
        let _ = fs::remove_dir_all(&folder);
    }
}
