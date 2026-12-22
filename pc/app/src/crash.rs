//! Error reports, opt-in (plan 10.3). When the app hits an error it can't carry on from,
//! what went wrong is written to a small file in the app's own folder. The next start
//! offers a report to copy, with "What happened" and phone names hidden, for the person
//! to send us themselves. Nothing is sent by itself, and the report says nothing about
//! the stream, the deck's keys or the person's files.

use std::path::{Path, PathBuf};

use crate::view::LogEntry;

/// The file in the app's folder.
pub const FILE: &str = "crash.txt";

/// Keep what went wrong in `folder` from now on. The usual handling still runs after it.
pub fn install(folder: PathBuf) {
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .map(|text| (*text).to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "no message".into());
        let place = info
            .location()
            .map(|at| format!("{}:{}", at.file(), at.line()))
            .unwrap_or_default();
        let thread = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_string();
        keep(&folder, &describe(&message, &place, &thread));
        usual(info);
    }));
}

/// What went wrong, in a few lines, with the person's own folder names taken out.
pub fn describe(message: &str, place: &str, thread: &str) -> String {
    let text = format!(
        "{} {} on {}\nWhen: {}\nWhere: {place} ({thread})\nWhat: {message}\n",
        deck_core::APP_NAME,
        deck_core::VERSION,
        std::env::consts::OS,
        when(),
    );
    private(&text)
}

/// The person's user folder and name out of the text: they show in file paths.
pub(crate) fn private(text: &str) -> String {
    let mut text = text.to_string();
    for (name, stand_in) in [
        ("USERPROFILE", "%USERPROFILE%"),
        ("HOME", "~"),
        ("USERNAME", "%USERNAME%"),
    ] {
        if let Ok(value) = std::env::var(name) {
            if value.len() > 2 {
                text = text.replace(&value, stand_in);
            }
        }
    }
    text
}

fn when() -> String {
    chrono::Utc::now().format("%Y-%m-%d %H:%M UTC").to_string()
}

/// Write it down; only the first error until the person has seen it, since later ones
/// usually follow from it.
pub fn keep(folder: &Path, text: &str) {
    let path = folder.join(FILE);
    if path.exists() {
        return;
    }
    let _ = std::fs::create_dir_all(folder);
    let _ = std::fs::write(path, text);
}

/// What went wrong last time, if anything.
pub fn read(folder: &Path) -> Option<String> {
    std::fs::read_to_string(folder.join(FILE))
        .ok()
        .filter(|text| !text.trim().is_empty())
}

/// Seen: forget it.
pub fn forget(folder: &Path) {
    let _ = std::fs::remove_file(folder.join(FILE));
}

/// The report to copy: what went wrong, then "What happened" with phone names hidden.
pub fn report(crash: &str, log: &[LogEntry]) -> String {
    let mut text = String::from("What went wrong\n\n");
    text.push_str(crash.trim());
    text.push_str("\n\nWhat happened before it\n\n");
    text.push_str(crate::engine::logs_text(log).trim());
    text.push('\n');
    private(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("deck-crash-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn only_the_first_error_is_kept_until_it_is_seen() {
        let folder = scratch("first");
        assert_eq!(read(&folder), None);
        keep(&folder, "first");
        keep(&folder, "second");
        assert_eq!(read(&folder).as_deref(), Some("first"));
        forget(&folder);
        assert_eq!(read(&folder), None);
        keep(&folder, "third");
        assert_eq!(read(&folder).as_deref(), Some("third"));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_description_says_what_where_and_which_version() {
        let text = describe("index out of range", "app/src/engine.rs:12", "main");
        assert!(text.contains(deck_core::VERSION));
        assert!(text.contains("Where: app/src/engine.rs:12 (main)"));
        assert!(text.contains("What: index out of range"));
    }

    #[test]
    fn the_report_hides_the_user_folder_and_phone_names() {
        let home = std::env::var("HOME")
            .or_else(|_| std::env::var("USERPROFILE"))
            .unwrap_or_default();
        let crash = format!("What: could not open {home}/decks/main.json\n");
        let log = vec![LogEntry {
            at: 0,
            what: "Asha's Pixel joined".into(),
            who: "Asha's Pixel".into(),
            tone: "ok",
        }];
        let text = report(&crash, &log);
        assert!(text.starts_with("What went wrong"));
        assert!(text.contains("What happened before it"));
        assert!(!text.contains("Asha"), "{text}");
        if home.len() > 2 {
            assert!(!text.contains(&home), "{text}");
        }
    }
}
