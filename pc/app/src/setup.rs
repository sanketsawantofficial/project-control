//! Settings changes, one at a time: each is made on a copy of the settings and saved at
//! once ("changes save by themselves"). Plain functions, so each is tested without a
//! window. Panic, Mic Guard and the check stay free forever (CLAUDE.md).

use deck_core::actions::action_type;
use deck_core::deck::{Action, Settings, KEY_COLORS, MAX_LABEL};

/// Mic Guard's choices, as the screen offers them.
pub const SILENT_MINUTES: [f64; 5] = [1.0, 2.0, 5.0, 10.0, 30.0];
pub const TALK_SECONDS: [f64; 4] = [2.0, 3.0, 5.0, 10.0];
/// The talking level a slider can set, in dB.
pub const QUIETEST_DB: f64 = -70.0;
pub const LOUDEST_DB: f64 = -10.0;

/// The person's own name on their phones: plain, short; empty for none.
pub fn set_name(settings: &mut Settings, name: &str) -> Result<(), String> {
    let name: String = name
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    if name.chars().count() > MAX_LABEL {
        return Err(format!("A name can be {MAX_LABEL} letters at most"));
    }
    settings.me_name = name;
    Ok(())
}

/// A chat the phones show: `site` is "twitch", "youtube" or "kick"; empty for none.
/// Kept as typed (trimmed); each phone reads it as a name, a handle or a link.
pub fn set_chat(settings: &mut Settings, site: &str, text: &str) -> Result<(), String> {
    let text = text.trim();
    if text.chars().count() > 200 || text.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("That isn't a channel name or a link".into());
    }
    let slot = match site {
        "twitch" => &mut settings.chat_twitch,
        "youtube" => &mut settings.chat_youtube,
        "kick" => &mut settings.chat_kick,
        _ => return Err("That isn't a chat site".into()),
    };
    *slot = text.to_string();
    Ok(())
}

/// Where another app is ("vmix" → "127.0.0.1:8088"), or its token; empty for none.
pub fn set_connection(settings: &mut Settings, name: &str, text: &str) -> Result<(), String> {
    let text = text.trim();
    // Panic's safe scene in another streaming app (plan 6.69): a name as the app has it
    if let Some(app) = name.strip_suffix(".safe") {
        if !matches!(app, "vmix" | "streamlabs") {
            return Err("Panic can't go through that app".into());
        }
        if text.chars().count() > 100 {
            return Err("A scene name is at most 100 letters".into());
        }
        if text.is_empty() {
            settings.connections.remove(name);
        } else {
            settings
                .connections
                .insert(name.to_string(), text.to_string());
        }
        return Ok(());
    }
    let app = deck_apps::app(name.strip_suffix(".token").unwrap_or(name))
        .ok_or("That isn't an app this PC knows")?;
    if !text.is_empty() {
        if name.ends_with(".token") {
            deck_apps::Connection::read(app, "", text)?;
        } else {
            let no_token = deck_apps::App {
                token: false,
                ..*app
            };
            deck_apps::Connection::read(&no_token, text, "")?;
        }
    }
    if text.is_empty() {
        settings.connections.remove(name);
    } else {
        settings
            .connections
            .insert(name.to_string(), text.to_string());
    }
    Ok(())
}

/// The person's own picture on their phones (plan 5.3): "picture:<id>" of one this
/// PC made, or empty for none.
pub fn set_me_picture(settings: &mut Settings, icon: &str) -> Result<(), String> {
    if !icon.is_empty() && deck_core::pictures::id_of(icon).is_none() {
        return Err("That picture can't be used".into());
    }
    settings.me_picture = icon.to_string();
    Ok(())
}

/// The person's colour on their phones: one of the key colours, or none.
pub fn set_me_color(settings: &mut Settings, color: &str) -> Result<(), String> {
    if !color.is_empty() && !KEY_COLORS.contains(&color) {
        return Err("That isn't one of the colours".into());
    }
    settings.me_color = color.to_string();
    Ok(())
}

// Panic

/// The scene Panic cuts to, if it has one.
pub fn safe_scene(settings: &Settings) -> Option<String> {
    settings
        .panic
        .iter()
        .find(|step| step.id == "scene")
        .and_then(|step| step.field("name"))
        .map(str::to_string)
}

/// A scene that looks like a safe one for Panic (plan 6.71): its name says BRB, right
/// back, starting, break, pause or away, the surest word first. Whole words, so a
/// "Breakfast show" is never taken for a break.
pub fn suggest_safe_scene(scenes: &[String]) -> Option<String> {
    const WORDS: [&str; 5] = ["starting", "break", "pause", "paused", "away"];
    let words = |scene: &String| {
        let name = scene.to_lowercase();
        let words: Vec<&str> = name
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .collect();
        format!(" {} ", words.join(" "))
    };
    let back = scenes.iter().find(|scene| {
        scene.to_lowercase().contains("brb") || words(scene).contains(" right back ")
    });
    back.or_else(|| {
        WORDS.iter().find_map(|word| {
            scenes
                .iter()
                .find(|scene| words(scene).contains(&format!(" {word} ")))
        })
    })
    .cloned()
}

/// Cut to this scene on Panic, or no scene at all. The scene step goes first, so the
/// screen is hidden before anything else.
pub fn set_safe_scene(settings: &mut Settings, scene: Option<&str>) {
    settings.panic.retain(|step| step.id != "scene");
    if let Some(scene) = scene.map(str::trim).filter(|scene| !scene.is_empty()) {
        settings.panic.insert(
            0,
            Action::new("scene", &[("name", scene), ("transition", "cut")]),
        );
    }
}

/// Panic mutes this source.
pub fn panic_mutes(settings: &Settings, source: &str) -> bool {
    settings
        .panic
        .iter()
        .any(|step| step.id == "mute" && step.field("source") == Some(source))
}

/// Mute this source on Panic, or not.
pub fn set_panic_mute(settings: &mut Settings, source: &str, on: bool) {
    settings
        .panic
        .retain(|step| !(step.id == "mute" && step.field("source") == Some(source)));
    if on && !source.trim().is_empty() {
        settings
            .panic
            .push(Action::new("mute", &[("source", source.trim())]));
    }
}

/// A ready-made start for Panic (plan 6.71): "all" hides the scene and mutes, "mute" only
/// mutes, "scene" only cuts to the safe scene. Steps added by hand stay. The safe scene
/// is the one set, or the one a scene's name suggests; with neither it stays unset.
pub fn start_panic(
    settings: &mut Settings,
    kind: &str,
    mic: &str,
    desktop: &str,
    suggested: Option<&str>,
) {
    let mutes = kind != "scene";
    set_panic_mute(settings, mic, mutes);
    set_panic_mute(settings, desktop, mutes);
    if kind == "mute" {
        set_safe_scene(settings, None);
    } else if !settings.panic.iter().any(|step| step.id == "scene") {
        set_safe_scene(settings, suggested);
    }
}

/// Panic's first steps, the first time OBS connects: mute the mic and desktop sound, and
/// cut to the scene whose name looks safe (BRB, Starting…), if OBS has one. Until the
/// hand test of beta.10 a new Panic did nothing, and phones had no Panic at all. Only
/// ever once, and never over steps already there. Gives the words for What happened.
pub fn first_panic(
    settings: &mut Settings,
    scenes: &[String],
    mic: Option<&str>,
    desktop: Option<&str>,
) -> Option<String> {
    if settings.panic_started {
        return None;
    }
    settings.panic_started = true;
    if !settings.panic.is_empty() {
        return None;
    }
    let safe = suggest_safe_scene(scenes);
    start_panic(
        settings,
        "all",
        mic.unwrap_or_default(),
        desktop.unwrap_or_default(),
        safe.as_deref(),
    );
    let mutes = settings.panic.iter().any(|step| step.id == "mute");
    match (safe, mutes) {
        (Some(scene), true) => Some(format!("Cuts to {scene} and mutes your sound")),
        (Some(scene), false) => Some(format!("Cuts to {scene}")),
        (None, true) => Some("Mutes your sound. Pick its scene in Deck › Panic".into()),
        (None, false) => None,
    }
}

/// Panic's other steps, in words, with where they are in the list: the ones the screen's
/// switches don't cover (hiding a camera, say).
pub fn other_panic_steps(settings: &Settings, sources: &[&str]) -> Vec<(usize, String)> {
    settings
        .panic
        .iter()
        .enumerate()
        .filter(|(_, step)| step.id != "scene")
        .filter(|(_, step)| {
            !(step.id == "mute" && step.field("source").is_some_and(|s| sources.contains(&s)))
        })
        .map(|(index, step)| (index, step_words(step)))
        .collect()
}

/// One Panic step in words: "Hide Webcam", "Mute Music".
pub fn step_words(step: &Action) -> String {
    let what = action_type(&step.id)
        .map(|kind| kind.label)
        .unwrap_or("Unknown step");
    match step.field("source").or(step.field("name")) {
        Some(target) => format!("{what}: {target}"),
        None => match step.field("seconds") {
            Some(seconds) => format!("{what}: {seconds} s"),
            None => what.to_string(),
        },
    }
}

/// The steps Panic may take, by the editor's name, for Add a step (plan 6.34).
pub fn panic_kinds() -> Vec<String> {
    deck_core::actions::panic_actions()
        .filter_map(action_type)
        .map(|kind| kind.label.to_string())
        .collect()
}

/// Add one step to Panic, by its name, with its scene or source when it needs one.
pub fn add_panic_step(settings: &mut Settings, kind: &str, value: &str) -> Result<(), String> {
    let found = deck_core::actions::panic_actions()
        .filter_map(action_type)
        .find(|each| each.label == kind)
        .ok_or_else(|| format!("Panic can't do {kind}"))?;
    let value = value.trim();
    let step = match found.fields.first() {
        Some(field) if field.required && value.is_empty() => {
            return Err(format!(
                "{}: type its {} first",
                found.label,
                field.label.to_lowercase()
            ));
        }
        Some(field) if !value.is_empty() => Action::new(found.id, &[(field.name, value)]),
        _ => Action::new(found.id, &[]),
    };
    settings.panic.push(step);
    Ok(())
}

/// What the new step needs picked, by kind, in the same order as [`panic_kinds`]:
/// "scene", "source" or "" (plan 6.62: a real list, not a box to type in).
pub fn panic_kind_needs() -> Vec<String> {
    deck_core::actions::panic_actions()
        .filter_map(action_type)
        .map(|kind| {
            match kind.fields.first().map(|field| field.kind) {
                Some(deck_core::actions::FieldKind::Scene) => "scene",
                Some(deck_core::actions::FieldKind::Source) => "source",
                _ => "",
            }
            .to_string()
        })
        .collect()
}

/// Swap two Panic steps: Up and Down swap a step with the one shown above or below it
/// in its own group (the safe scene and the mics sit in the list too, unshown).
pub fn swap_panic_steps(settings: &mut Settings, one: usize, other: usize) {
    if one < settings.panic.len() && other < settings.panic.len() {
        settings.panic.swap(one, other);
    }
}

pub fn remove_panic_step(settings: &mut Settings, index: usize) {
    if index < settings.panic.len() {
        settings.panic.remove(index);
    }
}

// Mic Guard

pub fn set_guard_on(settings: &mut Settings, on: bool) {
    settings.mic_guard.on = on;
}

/// The mic Mic Guard watches; empty for OBS's own Mic/Auxiliary Audio.
pub fn set_guard_source(settings: &mut Settings, source: &str) {
    settings.mic_guard.source = source.trim().to_string();
}

pub fn set_silent_minutes(settings: &mut Settings, minutes: f64) -> Result<(), String> {
    if !SILENT_MINUTES.contains(&minutes) {
        return Err("Pick one of the times offered".into());
    }
    settings.mic_guard.silent_minutes = minutes;
    Ok(())
}

pub fn set_talk_seconds(settings: &mut Settings, seconds: f64) -> Result<(), String> {
    if !TALK_SECONDS.contains(&seconds) {
        return Err("Pick one of the times offered".into());
    }
    settings.mic_guard.talk_seconds = seconds;
    Ok(())
}

/// How loud counts as talking, from the slider: 0 (quiet voice) to 1 (loud voice).
pub fn set_threshold(settings: &mut Settings, share: f64) {
    let share = share.clamp(0.0, 1.0);
    let db = QUIETEST_DB + share * (LOUDEST_DB - QUIETEST_DB);
    settings.mic_guard.threshold_db = (db * 2.0).round() / 2.0;
}

/// Where the slider sits for the talking level: 0 to 1.
pub fn threshold_share(settings: &Settings) -> f64 {
    ((settings.mic_guard.threshold_db - QUIETEST_DB) / (LOUDEST_DB - QUIETEST_DB)).clamp(0.0, 1.0)
}

/// A level in dB as a meter's fill: 0 (silence) to 1 (as loud as it gets).
pub fn level_share(db: f64) -> f64 {
    ((db - QUIETEST_DB) / (0.0 - QUIETEST_DB)).clamp(0.0, 1.0)
}

/// "2 minutes", "1 minute", "30 seconds".
pub fn minutes_words(minutes: f64) -> String {
    if minutes == 1.0 {
        "1 minute".into()
    } else {
        format!("{minutes} minutes")
    }
}

pub fn seconds_words(seconds: f64) -> String {
    format!("{seconds} seconds")
}

/// The apps first run looks for in the Start menu (final design, "Onboarding 3: apps
/// found on this PC"): a word in the shortcut's name, the app's name, what it adds, and
/// the use it goes with.
pub const KNOWN_APPS: [(&str, &str, &str, &str); 20] = [
    (
        "obs studio",
        "OBS Studio",
        "Scenes, your mic, clips and going live",
        "streaming",
    ),
    (
        "streamlabs",
        "Streamlabs",
        "Scenes, going live and replays in Streamlabs",
        "streaming",
    ),
    ("vmix", "vMix", "vMix functions on keys", "streaming"),
    (
        "voicemeeter",
        "VoiceMeeter",
        "Mute and gain for each channel",
        "streaming",
    ),
    (
        "teams",
        "Microsoft Teams",
        "Mute, camera, raise your hand and leave",
        "work",
    ),
    (
        "zoom",
        "Zoom",
        "Mute, camera, raise your hand and leave",
        "work",
    ),
    (
        "slack",
        "Slack",
        "Jump to, unreads, status and huddles",
        "work",
    ),
    (
        "powerpoint",
        "PowerPoint",
        "Next slide, black screen and a talk timer",
        "presenting",
    ),
    (
        "davinci resolve",
        "DaVinci Resolve",
        "Play, blade, marks and the Colour page",
        "editing",
    ),
    (
        "premiere pro",
        "Premiere Pro",
        "Play, cuts, markers and export",
        "editing",
    ),
    (
        "capcut",
        "CapCut",
        "Play, split, markers and export",
        "editing",
    ),
    (
        "vegas pro",
        "Vegas Pro",
        "Play, split, markers and undo",
        "editing",
    ),
    (
        "filmora",
        "Filmora",
        "Play, split, markers and export",
        "editing",
    ),
    (
        "photoshop",
        "Photoshop",
        "Brush, layers, undo and save",
        "editing",
    ),
    (
        "audacity",
        "Audacity",
        "Record, split and export",
        "editing",
    ),
    (
        "discord",
        "Discord",
        "Mute and deafen without leaving your game",
        "gaming",
    ),
    (
        "steam",
        "Steam",
        "Your games, with the mini deck over them",
        "gaming",
    ),
    (
        "spotify",
        "Spotify",
        "Play, next track and what's playing",
        "everyday",
    ),
    (
        "control center",
        "Elgato light",
        "Your Elgato light's level and warmth",
        "everyday",
    ),
    (
        "hue",
        "Philips Hue",
        "Your Hue lights, rooms and scenes",
        "everyday",
    ),
];

/// The known apps in the Start menu, each once, in [`KNOWN_APPS`]' order. Only the
/// shortcuts' names are read, on this PC; nothing is sent.
pub fn apps_found(
    installed: &[deck_core::laptop::InstalledApp],
) -> Vec<(&'static str, &'static str, &'static str)> {
    KNOWN_APPS
        .iter()
        .filter(|(word, ..)| {
            installed.iter().any(|app| {
                // Whole words only: "Steam" never matches "Steamworks", nor "Hue" "Huey"
                let name = app.name.to_lowercase();
                let words: Vec<&str> = name
                    .split(|c: char| !c.is_alphanumeric())
                    .filter(|w| !w.is_empty())
                    .collect();
                format!(" {} ", words.join(" ")).contains(&format!(" {word} "))
            })
        })
        .map(|(_, name, adds, uses)| (*name, *adds, *uses))
        .collect()
}

/// The call and chat apps Settings › Other apps checks (final design): Teams, Zoom,
/// Discord and Slack, each open now or not, from Windows' list of programs. An app that
/// isn't on this PC and isn't open is left out. Their keys use the app's own shortcuts,
/// so there's nothing to connect.
pub fn call_app_checks(
    running: &[String],
    installed: &[deck_core::laptop::InstalledApp],
) -> Vec<deck_core::runner::AppCheck> {
    const APPS: [(&str, &[&str], &str); 4] = [
        ("Teams", &["ms-teams.exe", "teams.exe"], "teams"),
        ("Zoom", &["zoom.exe"], "zoom"),
        ("Discord", &["discord.exe"], "discord"),
        ("Slack", &["slack.exe"], "slack"),
    ];
    APPS.iter()
        .filter_map(|(name, programs, word)| {
            let open = running.iter().any(|app| {
                programs
                    .iter()
                    .any(|program| app.eq_ignore_ascii_case(program))
            });
            let here = installed.iter().any(|app| {
                app.name
                    .to_lowercase()
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|w| w == *word)
            });
            (open || here).then(|| deck_core::runner::AppCheck {
                name: name.to_string(),
                ok: open,
                words: if open {
                    "Open now: its keys work".to_string()
                } else {
                    "Not open now: its keys work once it's open".to_string()
                },
            })
        })
        .collect()
}
