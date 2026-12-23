//! New deck from a template (module 65): a few ready decks to start from, each made of
//! built-in actions only. A scene key is made only for a scene OBS has; a mic key only
//! for the mic OBS names. Nothing here runs a program or opens a website.

use deck_core::actions::action_type;
use deck_core::deck::{short_label, Action, Body, Key, Page};

/// One template: its id, name, one line on what it's for, and its pages.
pub struct Template {
    pub id: &'static str,
    pub name: &'static str,
    pub line: &'static str,
    /// Pages by name, each a list of action ids (scene keys are added from OBS).
    pages: &'static [(&'static str, &'static [&'static str])],
    /// Its first page starts with a key for each of OBS's scenes (up to eight).
    scenes: bool,
    /// Needs OBS Studio: hidden by New deck's "Only decks that work without OBS".
    pub obs: bool,
    /// What it's for (deck_core::deck::USES): the first run offers these first.
    pub uses: &'static [&'static str],
}

/// What OBS and Settings › Other apps have, so keys point at real scenes, the real mic
/// and desktop audio, and a light that's set up.
#[derive(Clone, Debug, Default)]
pub struct Found {
    pub scenes: Vec<String>,
    pub mic: Option<String>,
    /// OBS's desktop audio, for the Mix page's bar.
    pub desktop: Option<String>,
    /// The first light set up: "elgato", or "hue" and its room. None: the light keys
    /// still come, and say Set up a light until one is.
    pub light: Option<(String, String)>,
}

// A key in a template, as text (final design's decks): an action id; "media:next" for a
// music key; or "Label|id|field=value" to name it and fill its fields. "$mic" and
// "$desktop" are OBS's own names, "$break" its break scene, and "$light" the light set up. Steps run in order
// when joined by "+", as in "Good night|light.off+work.minimize_all+lock".

pub static TEMPLATES: &[Template] = &[
    Template {
        id: "streaming",
        name: "Streaming",
        line: "Your scenes, mic, clip, record, going live and a Mix page of bars",
        pages: &[
            ("Scenes", &[]),
            (
                "Controls",
                &[
                    "mute.toggle",
                    "replay.save",
                    "record.toggle",
                    "stream.start",
                    "stream.stop",
                    "chapter.add",
                    "record.pause.toggle",
                    "studio.toggle",
                ],
            ),
            (
                "Mix",
                &[
                    "Mic|volume.slider|source=$mic",
                    "Desktop|volume.slider|source=$desktop",
                    "PC sound|pc.volume.slider",
                    "Fade|transition.slider",
                    "Mute all|mix.mute_all",
                    "Countdown|countdown|minutes=10",
                    "mute.toggle",
                    "Mute everywhere|mic.all.toggle",
                ],
            ),
        ],
        scenes: true,
        obs: true,
        uses: &["streaming"],
    },
    Template {
        id: "meetings",
        name: "Meetings",
        line: "Mute, camera, hand and leave in Zoom, Teams and Meet, and your desk",
        pages: &[
            (
                "Zoom",
                &[
                    // The page is Zoom's, so its keys don't say Zoom again
                    "Mute|zoom.mute",
                    "Camera|zoom.camera",
                    "Raise hand|zoom.hand",
                    "Share screen|zoom.share",
                    "Chat|zoom.chat",
                    "Leave|zoom.leave",
                ],
            ),
            (
                "Teams",
                &[
                    "Mute|teams.mute",
                    "Camera|teams.camera",
                    "Raise hand|teams.hand",
                    "Share screen|teams.share",
                    "Leave|teams.leave",
                ],
            ),
            (
                "Meet",
                &[
                    "Mute|meet.mute",
                    "Camera|meet.camera",
                    "Raise hand|meet.hand",
                    "Chat|meet.chat",
                ],
            ),
            (
                "Desk",
                &[
                    "Mute everywhere|mic.all.toggle",
                    "Notes|notes.mark",
                    "Focus 25 min|countdown|minutes=25",
                    "Light|light.toggle",
                    "PC sound|pc.volume.slider",
                    "lock",
                ],
            ),
        ],
        scenes: false,
        obs: false,
        uses: &["work"],
    },
    Template {
        id: "work",
        name: "Work",
        line: "Shortcuts, windows, files and your mic everywhere",
        pages: &[
            (
                "Shortcuts",
                &[
                    "work.copy",
                    "work.paste",
                    "work.cut",
                    "work.undo",
                    "work.redo",
                    "work.find",
                    "work.select_all",
                    "work.save",
                    "work.screenshot",
                ],
            ),
            (
                "Windows",
                &[
                    "work.switch_app",
                    "work.task_view",
                    "work.show_desktop",
                    "work.snap_left",
                    "work.snap_right",
                    "work.maximize",
                    "work.other_screen",
                    "work.next_desktop",
                    "work.previous_desktop",
                ],
            ),
            (
                "Apps and files",
                &[
                    "work.explorer",
                    "work.clipboard",
                    "work.emoji",
                    "Mute everywhere|mic.all.toggle",
                    "Focus 25 min|countdown|minutes=25",
                    "lock",
                ],
            ),
            // Snippets are your own words: two to start, and Edit deck adds the rest
            (
                "Snippets",
                &["Today's date|text|text={date}", "The time|text|text={time}"],
            ),
        ],
        scenes: false,
        obs: false,
        uses: &["work", "everyday"],
    },
    Template {
        id: "presenting",
        name: "Presenting",
        line: "Start, next, back, black screen and end your slides",
        pages: &[(
            "Slides",
            &[
                "present.start",
                "present.from_here",
                "present.previous",
                "present.next",
                "present.black",
                "present.end",
            ],
        )],
        scenes: false,
        obs: false,
        uses: &["presenting", "work"],
    },
    Template {
        id: "editing",
        name: "Editing",
        line: "Cut, colour and audio in DaVinci Resolve",
        pages: &[
            (
                "Cut",
                &[
                    "Play/stop|resolve.play",
                    "Blade|resolve.blade",
                    "Split|resolve.split",
                    "Select|resolve.select",
                    "Mark in|resolve.in",
                    "Mark out|resolve.out",
                    "Marker|resolve.marker",
                    "Snap|resolve.snap",
                    "Zoom to fit|resolve.fit",
                    "Zoom|keys.steps|down=ctrl+minus|up=ctrl+plus",
                    "Speed|keys.steps|down=j|up=l",
                    "Undo|resolve.undo",
                    "Redo|resolve.redo",
                    "Save|resolve.save",
                ],
            ),
            (
                "Colour",
                &[
                    "Colour page|hotkey|keys=shift+6",
                    "Add a node|hotkey|keys=alt+s",
                    "Bypass grades|hotkey|keys=shift+d",
                    "Grab a still|hotkey|keys=ctrl+alt+g",
                    "Edit page|hotkey|keys=shift+4",
                ],
            ),
            (
                "Audio",
                &[
                    "Fairlight page|hotkey|keys=shift+7",
                    "PC sound|pc.volume.slider",
                    "media:volume_mute",
                    "Deliver page|hotkey|keys=shift+8",
                ],
            ),
        ],
        scenes: false,
        obs: false,
        uses: &["editing"],
    },
    Template {
        id: "gaming",
        name: "Gaming",
        line: "Your game, Discord mute and deafen, and clips",
        pages: &[
            (
                "Game",
                &[
                    "Mute everywhere|mic.all.toggle",
                    "PC sound|pc.volume.slider",
                    "Game volume|app.volume.slider|program=front",
                    "work.screenshot",
                    "Stopwatch|stopwatch",
                    "Chat over the game|float.chat",
                    "Mini deck|float.mini",
                    "media:play_pause",
                    "media:next",
                ],
            ),
            ("Discord", &["discord.mute", "discord.deafen"]),
            ("Clips", &["replay.save", "chapter.add", "record.toggle"]),
        ],
        scenes: false,
        obs: false,
        uses: &["gaming"],
    },
    Template {
        id: "everyday",
        name: "Everyday",
        line: "Lights, music, a timer, your desk and Good night",
        pages: &[
            (
                "Home",
                &[
                    "Lamp|light.level",
                    "Warmth|light.warmth",
                    "Light|light.toggle",
                    "Timer 10 min|countdown|minutes=10",
                    "Good night|light.off+work.minimize_all+lock",
                ],
            ),
            (
                "Music",
                &[
                    "media:play_pause",
                    "media:previous",
                    "media:next",
                    "PC sound|pc.volume.slider",
                    "media:volume_mute",
                ],
            ),
            (
                "Desk",
                &[
                    "work.screenshot",
                    "work.explorer",
                    "work.clipboard",
                    "work.show_desktop",
                    "lock",
                ],
            ),
        ],
        scenes: false,
        obs: false,
        uses: &["everyday"],
    },
    Template {
        id: "blank",
        name: "Blank",
        line: "One empty page: add your own keys",
        pages: &[("Main", &[])],
        scenes: false,
        obs: false,
        uses: &[],
    },
];

/// Ready-made keys of several steps (plan 6.71), offered while adding a key: an id, one
/// line on what it does, the key as text (as in a template) and whether it needs OBS.
pub const READY_KEYS: &[(&str, &str, &str, bool)] = &[
    (
        "brb",
        "Puts your break scene on air and mutes every mic",
        "Be right back|scene+mic.all.mute|name=$break",
        true,
    ),
    (
        "clip-mark",
        "Saves the last moments and marks the place in your stream",
        "Clip and mark|replay.save+chapter.add",
        true,
    ),
    (
        "focus",
        "Mutes every mic and hides all windows",
        "Clear my desk|mic.all.mute+work.minimize_all",
        false,
    ),
    (
        "good-night",
        "Hides all windows, turns a Hue light off and locks this PC",
        "Good night|light.off+work.minimize_all+lock",
        false,
    ),
];

/// The ready-made key with this id, and its line; None when it isn't one, or none of it
/// can be made here. Be right back needs a break scene in OBS: muting alone isn't it.
pub fn ready_key(id: &str, found: &Found) -> Option<Key> {
    let (_, _, spec, _) = READY_KEYS.iter().find(|(ready, ..)| *ready == id)?;
    if spec.contains("$break") {
        crate::setup::suggest_safe_scene(&found.scenes)?;
    }
    key(spec, found)
}

/// The templates for the uses picked: those made for nothing else first (Everyday picked
/// means the Everyday deck, not Work, which suits it too), then those that also fit, then
/// the rest, each in its own order.
pub fn for_uses(uses: &[String]) -> Vec<&'static Template> {
    let picked = |of: &&str| uses.iter().any(|one| one.as_str() == *of);
    // Sounds alone has no deck of its own: everyday keys, never one that needs OBS
    let nothing_fits = !(TEMPLATES.iter())
        .any(|template| !template.uses.is_empty() && template.uses.iter().all(&picked));
    let place = |template: &Template| match template.uses {
        [] => 2,
        own if own.iter().all(&picked) => 0,
        own if own.iter().any(&picked) => 1,
        _ if template.id == "everyday" && nothing_fits => 0,
        _ => 2,
    };
    let mut list: Vec<&'static Template> = TEMPLATES.iter().collect();
    list.sort_by_key(|template| place(template)); // a stable sort: their own order stays
    list
}

/// The decks first run makes: every one your picks cover, or everyday keys when none is.
pub fn for_picks(uses: &[String]) -> Vec<&'static Template> {
    let mut list = for_uses(uses);
    let picked = |of: &&str| uses.iter().any(|one| one.as_str() == *of);
    let covered = (list.iter())
        .filter(|template| !template.uses.is_empty() && template.uses.iter().all(&picked))
        .count();
    list.truncate(covered.max(1));
    list
}

/// The template with this id.
pub fn template(id: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|template| template.id == id)
}

impl Template {
    /// Its pages, with keys for what OBS has. An action whose required fields can't be
    /// filled (a mic key with no mic found) is left out rather than left broken.
    /// Before OBS's scenes are known their page goes last: the deck opens on keys, not on an
    /// empty page.
    pub fn pages(&self, found: &Found) -> Vec<Page> {
        let mut pages: Vec<Page> = self
            .pages
            .iter()
            .enumerate()
            .map(|(index, (name, ids))| {
                let mut keys: Vec<Key> = Vec::new();
                if self.scenes && index == 0 {
                    for scene in found.scenes.iter().take(8) {
                        let label = short_label(scene);
                        keys.push(Key::new(&label, Action::new("scene", &[("name", scene)])));
                    }
                }
                keys.extend(ids.iter().filter_map(|id| key(id, found)));
                Page::new(name, keys)
            })
            .collect();
        if self.scenes && pages.len() > 1 && pages[0].keys.is_empty() {
            pages.rotate_left(1);
        }
        pages
    }

    /// The names on its keys, for the card's preview.
    pub fn preview(&self, found: &Found) -> Vec<String> {
        self.pages(found)
            .iter()
            .flat_map(|page| page.keys.iter().map(|key| key.label.clone()))
            .collect()
    }

    /// The names on its first page's keys: what the phone shows when the deck opens.
    pub fn first_page(&self, found: &Found) -> Vec<String> {
        let pages = self.pages(found);
        let first = pages.first().map(|page| page.keys.as_slice());
        first
            .unwrap_or_default()
            .iter()
            .map(|key| key.label.clone())
            .collect()
    }

    /// The icons on its keys, in the same order: the first action's drawing.
    pub fn icons(&self, found: &Found) -> Vec<&'static str> {
        self.pages(found)
            .iter()
            .flat_map(|page| {
                page.keys.iter().map(|key| match &key.body {
                    Body::Folder(_) => "folder",
                    Body::Steps(steps) => steps.first().map_or("app", deck_core::actions::icon_of),
                })
            })
            .collect()
    }
}

/// The deck the first run made before OBS was there gets what OBS has now. Untouched since,
/// it's made again whole (its mic and sound keys too); changed by hand, only its empty
/// scenes page is filled.
pub fn fill_from_obs(
    settings: &mut deck_core::deck::Settings,
    scenes: &[String],
    mic: Option<String>,
    desktop: Option<String>,
) {
    if settings.deck_waits_for_obs.is_empty() || scenes.is_empty() {
        return;
    }
    let id = std::mem::take(&mut settings.deck_waits_for_obs);
    let Some(profile) = settings.profiles.iter_mut().find(|p| p.id == id) else {
        return;
    };
    let Some(template) = TEMPLATES
        .iter()
        .find(|t| t.obs && t.name.eq_ignore_ascii_case(&profile.name))
    else {
        return;
    };
    let shape = |pages: &[Page]| -> Vec<(String, Vec<String>)> {
        pages
            .iter()
            .map(|page| {
                let labels = page.keys.iter().map(|key| key.label.clone()).collect();
                (page.name.clone(), labels)
            })
            .collect()
    };
    let full = template.pages(&Found {
        scenes: scenes.to_vec(),
        mic,
        desktop,
        light: None,
    });
    if shape(&profile.pages) == shape(&template.pages(&Found::default())) {
        profile.pages = full;
    } else if let Some(filled) = full.into_iter().next() {
        // It waits at the end until now; the pages stay in the order the person left them
        let waiting = |page: &&mut Page| page.keys.is_empty() && page.name == filled.name;
        if let Some(page) = profile.pages.iter_mut().find(waiting) {
            page.keys = filled.keys;
        }
    }
}

/// The light keys' own actions for the light set up: an Elgato light, or a Hue room.
/// With none set up, the Elgato's, which say Set up a light until one is.
fn light_action(what: &str, found: &Found) -> (String, Vec<(String, String)>) {
    let (app, room) = found
        .light
        .clone()
        .unwrap_or_else(|| ("elgato".into(), String::new()));
    let id = match (app.as_str(), what) {
        ("hue", "off") => "hue.off",
        ("hue", "toggle") => "hue.toggle",
        ("hue", "level") => "hue.level",
        ("hue", "warmth") => "hue.warmth",
        // The Elgato light has no "off" of its own: level 0 is off, so Good night leaves it
        (_, "level") => "elgato.level",
        (_, "warmth") => "elgato.warmth",
        _ => "elgato.toggle",
    };
    let fields = if app == "hue" && !room.is_empty() {
        vec![("room".to_string(), room)]
    } else {
        Vec::new()
    };
    (id.to_string(), fields)
}

/// One step of a template key: "id", "media:next" or "light.level"; None when it can't
/// be made whole here (a mic key with no mic found).
fn step(spec: &str, extra: &[(&str, &str)], found: &Found) -> Option<Action> {
    let (id, media) = match spec.split_once(':') {
        Some((id, value)) => (id, Some(value)),
        None => (spec, None),
    };
    let (id, mut fields): (String, Vec<(String, String)>) = match id.strip_prefix("light.") {
        Some(what) => {
            // An Elgato light has no "off": Good night leaves it out
            if what == "off" && found.light.as_ref().is_none_or(|(app, _)| app != "hue") {
                return None;
            }
            light_action(what, found)
        }
        None => (id.to_string(), Vec::new()),
    };
    for (name, value) in extra {
        let value = match *value {
            "$mic" => found.mic.clone()?,
            "$desktop" => found.desktop.clone()?,
            "$break" => crate::setup::suggest_safe_scene(&found.scenes)?,
            other => other.to_string(),
        };
        fields.push((name.to_string(), value));
    }
    let kind = action_type(&id)?;
    for field in kind.fields.iter().filter(|field| field.required) {
        if fields.iter().any(|(name, _)| name == field.name) {
            continue;
        }
        match (field.name, &found.mic, media) {
            // A break of ten minutes, to change on the key
            ("minutes", _, _) => fields.push(("minutes".into(), "10".into())),
            ("source", Some(mic), _) => fields.push(("source".into(), mic.clone())),
            ("key", _, Some(value)) => fields.push(("key".into(), value.to_string())),
            _ => return None,
        }
    }
    let pairs: Vec<(&str, &str)> = fields
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    Some(Action::new(kind.id, &pairs))
}

fn key(spec: &str, found: &Found) -> Option<Key> {
    // "Label|id|field=value": a name of its own and its fields filled
    let mut parts = spec.split('|');
    let (label, steps) = match (parts.next(), parts.next()) {
        (Some(label), Some(steps)) => (Some(label), steps),
        (Some(steps), None) => (None, steps),
        _ => return None,
    };
    let extra: Vec<(&str, &str)> = parts.filter_map(|pair| pair.split_once('=')).collect();
    let mut actions: Vec<Action> = Vec::new();
    for (at, part) in steps.split('+').enumerate() {
        // Fields after the steps belong to the first step
        let fields: &[(&str, &str)] = if at == 0 { &extra } else { &[] };
        match step(part, fields, found) {
            Some(action) => actions.push(action),
            // One step can't be made: a key of one step is left out, a longer key goes on without it
            None if steps.contains('+') => continue,
            None => return None,
        }
    }
    let first = actions.first()?.clone();
    let media = steps.split_once(':').map(|(_, value)| value);
    let label = match (label, first.id.as_str(), media) {
        (Some(label), _, _) => label,
        (None, "mute.toggle", _) => "Mic",
        (None, "media", Some(key)) => deck_core::actions::media_name(key)?,
        (None, id, _) => action_type(id)?.label,
    };
    let mut key = Key::new(label, first);
    if actions.len() > 1 {
        key.body = deck_core::deck::Body::Steps(actions);
    }
    Some(key)
}
