//! Settings › Modes (final design): the modes in order, what starts each and what it
//! changes, a switch to let them switch by themselves, and a mode picked by hand from the
//! status island's menu.

use deck_core::deck::{Hours, Settings};
use deck_core::modes::{self, Mode, Starts};
use slint::{ComponentHandle, Model, SharedString};

use super::settings::change_setting;
use super::{model, AppWindow, ModeRow, SettingsModel};
use crate::engine::Engine;
use crate::view::View;

/// The deck choice that leaves the phones' deck alone.
pub const KEEP_DECK: &str = "Leave the deck as it is";
/// The accent choice that keeps Look and feel's.
pub const KEEP_ACCENT: &str = "Keep Look and feel's accent";

/// "Home: live · Phone: Streaming deck · Quiet alerts · Accent: Teal"
pub fn changes_words(mode: &Mode) -> String {
    let mut said = vec!["Its own Home".to_string()];
    if !mode.deck.is_empty() {
        said.push(format!("Phones: {} deck", mode.deck));
    }
    if mode.quiet {
        said.push("Quiet alerts".into());
    }
    if let Some(accent) = crate::looks::ACCENTS.iter().find(|a| a.id == mode.accent) {
        said.push(format!("Accent: {}", accent.name));
    }
    said.join(" · ")
}

fn row(mode: &Mode, on: bool) -> ModeRow {
    let (kind, apps, days, from, to) = match &mode.starts {
        Starts::Live => ("live", String::new(), Vec::new(), "", ""),
        Starts::Apps(apps) => ("apps", apps.join(", "), Vec::new(), "", ""),
        Starts::Hours(hours) => (
            "hours",
            String::new(),
            hours.days.clone(),
            hours.start.as_str(),
            hours.end.as_str(),
        ),
    };
    let accent = crate::looks::ACCENTS
        .iter()
        .find(|a| a.id == mode.accent)
        .map_or(KEEP_ACCENT, |a| a.name);
    ModeRow {
        id: mode.id.as_str().into(),
        name: mode.name.as_str().into(),
        starts: modes::starts_words(&mode.starts).into(),
        changes: changes_words(mode).into(),
        on,
        kind: kind.into(),
        apps: apps.into(),
        days: model((0..7u8).map(|day| days.contains(&day)).collect()),
        from: from.into(),
        to: to.into(),
        deck: if mode.deck.is_empty() {
            KEEP_DECK.into()
        } else {
            mode.deck.as_str().into()
        },
        quiet: mode.quiet,
        accent: accent.into(),
    }
}

/// Settings › Modes' rows and choices.
pub(super) fn fill(m: &mut SettingsModel, view: &View) {
    let settings = &view.settings;
    m.modes = model(
        settings
            .modes
            .iter()
            .map(|mode| row(mode, view.mode.as_deref() == Some(mode.id.as_str())))
            .collect(),
    );
    m.modes_auto = settings.modes_auto;
    m.modes_full = settings.modes.len() >= modes::MAX_MODES;
    let mut decks = vec![SharedString::from(KEEP_DECK)];
    decks.extend(
        settings
            .profiles
            .iter()
            .map(|p| SharedString::from(p.name.as_str())),
    );
    m.mode_decks = model(decks);
    let mut accents = vec![SharedString::from(KEEP_ACCENT)];
    accents.extend(
        crate::looks::ACCENTS
            .iter()
            .map(|a| SharedString::from(a.name)),
    );
    m.mode_accents = model(accents);
}

/// The status island's menu: no mode, then each mode, the one on first marked.
pub(super) fn menu(window: &AppWindow, view: &View) {
    let names: Vec<SharedString> = view
        .settings
        .modes
        .iter()
        .map(|mode| mode.name.as_str().into())
        .collect();
    let ids: Vec<SharedString> = view
        .settings
        .modes
        .iter()
        .map(|mode| mode.id.as_str().into())
        .collect();
    if window.get_mode_names().iter().collect::<Vec<_>>() != names {
        window.set_mode_names(model(names));
        window.set_mode_ids(model(ids));
    }
    let on: SharedString = view.mode.clone().unwrap_or_default().into();
    if window.get_mode_on() != on {
        window.set_mode_on(on);
    }
    let shown = view.settings.modes_auto || view.mode.is_some();
    if window.get_modes_shown() != shown {
        window.set_modes_shown(shown);
    }
}

fn with_mode(settings: &mut Settings, id: &str) -> Result<usize, String> {
    settings
        .modes
        .iter()
        .position(|mode| mode.id == id)
        .ok_or_else(|| "That mode was removed".to_string())
}

fn clock(text: &str) -> Result<String, String> {
    let text = text.trim();
    let (h, m) = text
        .split_once(':')
        .ok_or_else(|| "Type a time like 09:00".to_string())?;
    let (h, m): (u32, u32) = (
        h.parse()
            .map_err(|_| "Type a time like 09:00".to_string())?,
        m.parse()
            .map_err(|_| "Type a time like 09:00".to_string())?,
    );
    if h > 23 || m > 59 {
        return Err("Type a time like 09:00".into());
    }
    Ok(format!("{h:02}:{m:02}"))
}

/// One field of a mode, as Settings › Modes' editor sends it.
pub fn set(settings: &mut Settings, id: &str, field: &str, value: &str) -> Result<(), String> {
    let at = with_mode(settings, id)?;
    let profiles: Vec<String> = settings.profiles.iter().map(|p| p.name.clone()).collect();
    let mode = &mut settings.modes[at];
    match field {
        "name" => {
            let name = value.trim();
            if name.is_empty() {
                return Err("A mode needs a name".into());
            }
            mode.name = name.chars().take(40).collect();
        }
        "kind" => {
            mode.starts = match value {
                "live" => Starts::Live,
                "apps" => Starts::Apps(Vec::new()),
                _ => Starts::Hours(Hours {
                    days: vec![0, 1, 2, 3, 4],
                    start: "09:00".into(),
                    end: "17:00".into(),
                }),
            };
        }
        "apps" => {
            let apps: Vec<String> = value
                .split([',', ' '])
                .map(|app| app.trim().to_lowercase())
                .filter(|app| !app.is_empty())
                .map(|app| {
                    if app.ends_with(".exe") {
                        app
                    } else {
                        format!("{app}.exe")
                    }
                })
                .take(8)
                .collect();
            mode.starts = Starts::Apps(apps);
        }
        "day" => {
            let day: u8 = value.parse().map_err(|_| "No such day".to_string())?;
            if let Starts::Hours(hours) = &mut mode.starts {
                if hours.days.contains(&day) {
                    if hours.days.len() == 1 {
                        return Err("Keep at least one day".into());
                    }
                    hours.days.retain(|d| *d != day);
                } else if day < 7 {
                    hours.days.push(day);
                    hours.days.sort_unstable();
                }
            }
        }
        "from" | "to" => {
            let time = clock(value)?;
            if let Starts::Hours(hours) = &mut mode.starts {
                if field == "from" {
                    hours.start = time;
                } else {
                    hours.end = time;
                }
            }
        }
        "deck" => {
            mode.deck = if value == KEEP_DECK || !profiles.iter().any(|p| p == value) {
                String::new()
            } else {
                value.to_string()
            };
        }
        "quiet" => mode.quiet = value == "true",
        "accent" => {
            mode.accent = crate::looks::ACCENTS
                .iter()
                .find(|a| a.name == value)
                .map(|a| a.id.to_string())
                .unwrap_or_default();
        }
        _ => return Err("The app doesn't know that yet".into()),
    }
    Ok(())
}

pub(super) fn connect(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_mode_set(move |id, field, value| {
        change_setting(&doing, |s| set(s, &id, &field, &value));
    });
    let doing = engine.clone();
    window.on_mode_move(move |id, by| {
        change_setting(&doing, |s| {
            let at = with_mode(s, &id)?;
            let to = at as i32 + by;
            if to >= 0 && (to as usize) < s.modes.len() {
                s.modes.swap(at, to as usize);
            }
            Ok(())
        });
    });
    let doing = engine.clone();
    window.on_mode_remove(move |id| {
        change_setting(&doing, |s| {
            let at = with_mode(s, &id)?;
            s.modes.remove(at);
            Ok(())
        });
    });
    let doing = engine.clone();
    let weak = window.as_weak();
    window.on_mode_add(move || {
        let mut made = String::new();
        change_setting(&doing, |s| {
            if s.modes.len() >= modes::MAX_MODES {
                return Err(format!("{} modes at most", modes::MAX_MODES));
            }
            let id = modes::new_id(&s.modes);
            s.modes.push(Mode {
                id: id.clone(),
                name: "New mode".into(),
                starts: Starts::Hours(Hours {
                    days: vec![0, 1, 2, 3, 4],
                    start: "09:00".into(),
                    end: "17:00".into(),
                }),
                deck: String::new(),
                quiet: false,
                accent: String::new(),
                home: modes::plain_home(),
            });
            made = id;
            Ok(())
        });
        if let Some(window) = weak.upgrade() {
            window.set_mode_editing(made.into());
        }
    });
    let doing = engine.clone();
    window.on_set_modes_auto(move |on| {
        change_setting(&doing, |s| {
            s.modes_auto = on;
            Ok(())
        });
    });
    let doing = engine.clone();
    window.on_pick_mode(move |id| {
        doing.pick_mode((!id.is_empty()).then_some(id.as_str()));
    });
}
