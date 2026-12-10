//! New deck from a template (module 65): a few ready decks to start from, each made of
//! built-in actions only. A scene key is made only for a scene OBS has; a mic key only
//! for the mic OBS names. Nothing here runs a program or opens a website.

use deck_core::actions::action_type;
use deck_core::deck::{Action, Key, Page, MAX_LABEL};

/// One template: its id, name, one line on what it's for, and its pages.
pub struct Template {
    pub id: &'static str,
    pub name: &'static str,
    pub line: &'static str,
    /// Pages by name, each a list of action ids (scene keys are added from OBS).
    pages: &'static [(&'static str, &'static [&'static str])],
    /// Its first page starts with a key for each of OBS's scenes (up to four).
    scenes: bool,
    /// Needs OBS Studio: hidden by New deck's "Only decks that work without OBS".
    pub obs: bool,
    /// What it's for (deck_core::deck::USES): the first run offers these first.
    pub uses: &'static [&'static str],
}

/// What OBS has, so keys point at real scenes and the real mic.
#[derive(Clone, Debug, Default)]
pub struct Found {
    pub scenes: Vec<String>,
    pub mic: Option<String>,
}

pub static TEMPLATES: &[Template] = &[
    Template {
        id: "streaming",
        name: "Streaming",
        line: "Your scenes, mic, clip, record and going live",
        pages: &[(
            "Main",
            &[
                "mute.toggle",
                "replay.save",
                "record.toggle",
                "stream.start",
                "stream.stop",
            ],
        )],
        scenes: true,
        obs: true,
        uses: &["streaming"],
    },
    Template {
        id: "meetings",
        name: "Meetings",
        line: "Mute, camera, hand and leave in Zoom, Teams and Meet",
        pages: &[
            (
                "Zoom",
                &[
                    "zoom.mute",
                    "zoom.camera",
                    "zoom.hand",
                    "zoom.share",
                    "zoom.chat",
                    "zoom.leave",
                ],
            ),
            (
                "Teams",
                &[
                    "teams.mute",
                    "teams.camera",
                    "teams.hand",
                    "teams.share",
                    "teams.leave",
                ],
            ),
            (
                "Meet",
                &["meet.mute", "meet.camera", "meet.hand", "meet.chat"],
            ),
        ],
        scenes: false,
        obs: false,
        uses: &["work"],
    },
    Template {
        id: "work",
        name: "Work",
        line: "Copy, paste, screenshots, windows and your mic everywhere",
        pages: &[(
            "Main",
            &[
                "work.copy",
                "work.paste",
                "work.undo",
                "work.screenshot",
                "work.switch_app",
                "work.show_desktop",
                "mic.all.toggle",
                "lock",
            ],
        )],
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
        line: "Play, cut, mark and save in DaVinci Resolve",
        pages: &[(
            "Resolve",
            &[
                "resolve.play",
                "resolve.blade",
                "resolve.marker",
                "resolve.undo",
                "resolve.redo",
                "resolve.save",
            ],
        )],
        scenes: false,
        obs: false,
        uses: &["editing"],
    },
    Template {
        id: "gaming",
        name: "Gaming",
        line: "Discord mute and deafen, your mic, screenshots and music",
        pages: &[(
            "Main",
            &[
                "discord.mute",
                "discord.deafen",
                "mic.all.toggle",
                "work.screenshot",
                "media:play_pause",
                "media:volume_down",
                "media:volume_up",
            ],
        )],
        scenes: false,
        obs: false,
        uses: &["gaming"],
    },
    Template {
        id: "everyday",
        name: "Everyday",
        line: "Music, volume, screenshots, your files and lock",
        pages: &[(
            "Main",
            &[
                "media:play_pause",
                "media:previous",
                "media:next",
                "media:volume_down",
                "media:volume_up",
                "media:volume_mute",
                "work.screenshot",
                "work.explorer",
                "lock",
            ],
        )],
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

/// The templates for the uses picked first, then the rest, each in its own order.
pub fn for_uses(uses: &[String]) -> Vec<&'static Template> {
    let fits = |template: &Template| template.uses.iter().any(|u| uses.iter().any(|p| p == u));
    let mut list: Vec<&'static Template> = TEMPLATES.iter().filter(|t| fits(t)).collect();
    list.extend(TEMPLATES.iter().filter(|t| !fits(t)));
    list
}

/// The template with this id.
pub fn template(id: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|template| template.id == id)
}

impl Template {
    /// Its pages, with keys for what OBS has. An action whose required fields can't be
    /// filled (a mic key with no mic found) is left out rather than left broken.
    pub fn pages(&self, found: &Found) -> Vec<Page> {
        self.pages
            .iter()
            .enumerate()
            .map(|(index, (name, ids))| {
                let mut keys: Vec<Key> = Vec::new();
                if self.scenes && index == 0 {
                    for scene in found.scenes.iter().take(4) {
                        let label: String = scene.chars().take(MAX_LABEL).collect();
                        keys.push(Key::new(&label, Action::new("scene", &[("name", scene)])));
                    }
                }
                keys.extend(ids.iter().filter_map(|id| key(id, found)));
                Page::new(name, keys)
            })
            .collect()
    }

    /// The names on its keys, for the card's preview.
    pub fn preview(&self, found: &Found) -> Vec<String> {
        self.pages(found)
            .iter()
            .flat_map(|page| page.keys.iter().map(|key| key.label.clone()))
            .collect()
    }
}

fn key(id: &str, found: &Found) -> Option<Key> {
    // "media:next": a music key with its key picked
    let (id, media) = match id.split_once(':') {
        Some((id, value)) => (id, Some(value)),
        None => (id, None),
    };
    let kind = action_type(id)?;
    let mut fields: Vec<(&str, &str)> = Vec::new();
    for field in kind.fields.iter().filter(|field| field.required) {
        match (field.name, &found.mic, media) {
            ("source", Some(mic), _) => fields.push(("source", mic.as_str())),
            ("key", _, Some(value)) => fields.push(("key", value)),
            _ => return None,
        }
    }
    let label = match (id, media) {
        ("mute.toggle", _) => "Mic",
        (_, Some("play_pause")) => "Play/pause",
        (_, Some("next")) => "Next track",
        (_, Some("previous")) => "Previous track",
        (_, Some("volume_up")) => "Volume up",
        (_, Some("volume_down")) => "Volume down",
        (_, Some("volume_mute")) => "Sound on/off",
        _ => kind.label,
    };
    Some(Key::new(label, Action::new(kind.id, &fields)))
}
