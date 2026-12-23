//! Decks that come onto the phone by themselves, when the person asks for it (module 26).
//!
//! A deck can name programs ("ms-teams.exe"): when one comes to the front of the PC, the
//! phone shows that deck, and the deck from before comes back once those programs are
//! closed. Never while live with the live deck up. One deck can be the live deck: it comes up when the stream
//! starts, and the deck from before comes back when it ends, unless the person changed
//! decks meanwhile. A deck can have working hours: it comes up when they start and the
//! deck from before comes back when they end; never while live, where the live deck wins.
//!
//! Only the file name of the program in front is read, never a window title or anything
//! on the screen, and it never leaves the PC. Changes are edge-triggered: a deck picked
//! by hand stays until something new happens.

use std::collections::HashMap;

use crate::deck::Settings;

/// How programs are named on screens. Anything else: its file name, without ".exe".
const APP_NAMES: &[(&str, &str)] = &[
    ("ms-teams.exe", "Teams"),
    ("teams.exe", "Teams (classic)"),
    ("zoom.exe", "Zoom"),
    ("slack.exe", "Slack"),
    ("discord.exe", "Discord"),
    ("powerpnt.exe", "PowerPoint"),
    ("winword.exe", "Word"),
    ("excel.exe", "Excel"),
    ("outlook.exe", "Outlook"),
    ("obs64.exe", "OBS"),
    ("obs32.exe", "OBS"),
    ("obs.exe", "OBS"),
    ("chrome.exe", "Chrome"),
    ("msedge.exe", "Edge"),
    ("firefox.exe", "Firefox"),
    ("spotify.exe", "Spotify"),
    ("code.exe", "VS Code"),
    ("explorer.exe", "File Explorer"),
    ("resolve.exe", "DaVinci Resolve"),
    ("adobe premiere pro.exe", "Premiere Pro"),
    ("capcut.exe", "CapCut"),
    ("vegas190.exe", "Vegas Pro"),
    ("vegas200.exe", "Vegas Pro"),
    ("vegas210.exe", "Vegas Pro"),
    ("vegas220.exe", "Vegas Pro"),
    ("vegas230.exe", "Vegas Pro"),
    ("filmora.exe", "Filmora"),
    ("wondershare filmora.exe", "Filmora"),
    ("photoshop.exe", "Photoshop"),
];

/// A program's name for people: "Zoom", or its file name without ".exe".
pub fn app_name(program: &str) -> String {
    let program = program.to_lowercase();
    if let Some((_, name)) = APP_NAMES.iter().find(|(file, _)| *file == program) {
        return name.to_string();
    }
    let base = program.strip_suffix(".exe").unwrap_or(&program);
    let mut letters = base.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// A deck to bring up, and the words that say why.
#[derive(Debug, Clone, PartialEq)]
pub struct Switch {
    pub deck: String,
    pub words: String,
}

#[derive(Default)]
pub struct AutoSwitch {
    front: String,
    live: bool,
    before_live: Option<String>,
    in_hours: HashMap<String, bool>,
    before_hours: Option<String>,
    /// A program brought its deck up: the deck from before, the one it brought, and the
    /// program.
    before_app: Option<(String, String, String)>,
}

impl AutoSwitch {
    pub fn new() -> AutoSwitch {
        AutoSwitch::default()
    }

    /// Whether any deck names programs, so the program in front is worth reading.
    pub fn watches_apps(settings: &Settings) -> bool {
        settings.profiles.iter().any(|p| !p.apps.is_empty())
    }

    /// The program in front of the PC, now.
    pub fn front_changed(&mut self, settings: &Settings, program: &str) -> Option<Switch> {
        let program = program.to_lowercase();
        if program == self.front {
            return None;
        }
        self.front = program.clone();
        if program.is_empty() || settings.profile().apps.contains(&program) {
            return None; // nothing in front, or the deck in use is already for it
        }
        if self.live && settings.profile().on_live {
            return None; // a stream keeps its deck, whatever opens meanwhile
        }
        let target = settings
            .profiles
            .iter()
            .find(|p| p.apps.contains(&program))?;
        let current = settings.profile().name.clone();
        // From one program's deck to another's: the deck from before both comes back
        let before = match self.before_app.take() {
            Some((before, brought, _)) if brought == current => before,
            _ => current,
        };
        let words = format!("{} deck: {} is in front", target.name, app_name(&program));
        self.before_app = Some((before, target.name.clone(), program));
        Some(Switch {
            deck: target.name.clone(),
            words,
        })
    }

    /// A program's deck is up, so whether that program is still open is worth reading.
    pub fn waits_for_a_close(&self) -> bool {
        self.before_app.is_some()
    }

    /// The programs open on the PC, now: once none of the deck's is, the deck from before
    /// comes back, unless another was picked meanwhile.
    pub fn open_now(&mut self, settings: &Settings, running: &[String]) -> Option<Switch> {
        let (before, brought, program) = self.before_app.clone()?;
        let current = settings.profile();
        if current.name != brought {
            self.before_app = None;
            return None;
        }
        let open = |app: &String| running.iter().any(|one| one.eq_ignore_ascii_case(app));
        // An empty list is a list Windows didn't give, never a PC with nothing open
        if running.is_empty() || current.apps.iter().any(open) {
            return None;
        }
        self.before_app = None;
        settings.profiles.iter().find(|p| p.name == before)?;
        Some(Switch {
            words: format!("{before} deck: {} closed", app_name(&program)),
            deck: before,
        })
    }

    /// The stream started or ended, as OBS confirmed.
    pub fn live_changed(&mut self, settings: &Settings, live: bool) -> Option<Switch> {
        if live == self.live {
            return None;
        }
        self.live = live;
        let target = settings.profiles.iter().find(|p| p.on_live)?;
        let current = settings.profile().name.clone();
        if live {
            if current == target.name {
                return None;
            }
            self.before_live = Some(current);
            return Some(Switch {
                deck: target.name.clone(),
                words: format!("{} deck: you're live", target.name),
            });
        }
        let before = self.before_live.take()?;
        let exists = settings.profiles.iter().any(|p| p.name == before);
        (exists && current == target.name).then(|| Switch {
            words: format!("{before} deck: the stream ended"),
            deck: before,
        })
    }

    /// The PC's clock, now: weekday 0 (Monday) to 6, minutes since midnight.
    pub fn hours_tick(&mut self, settings: &Settings, weekday: u8, minute: u32) -> Option<Switch> {
        let mut said = None;
        let mut current = settings.profile().name.clone();
        for profile in &settings.profiles {
            let Some(hours) = &profile.hours else {
                self.in_hours.remove(&profile.name);
                continue;
            };
            let inside = hours.covers(weekday, minute);
            let was = self.in_hours.insert(profile.name.clone(), inside);
            if was == Some(inside) || self.live {
                continue;
            }
            if inside && current != profile.name {
                self.before_hours = Some(current.clone());
                current = profile.name.clone();
                said = Some(Switch {
                    deck: profile.name.clone(),
                    words: format!("{} deck: working hours", profile.name),
                });
            } else if !inside && was == Some(true) && current == profile.name {
                if let Some(before) = self.before_hours.take() {
                    if settings.profiles.iter().any(|p| p.name == before) {
                        current = before.clone();
                        said = Some(Switch {
                            words: format!("{before} deck: working hours are over"),
                            deck: before,
                        });
                    }
                }
            }
        }
        said
    }
}
