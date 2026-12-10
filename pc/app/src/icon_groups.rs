//! The key editor's icon picker in groups (module 71). Kept apart from `icons.rs`,
//! which holds only the drawings the phone shares.

use crate::icons::{icon, ICONS};

/// The icon picker's groups, in order: every icon is in exactly one.
pub static GROUPS: &[(&str, &[&str])] = &[
    (
        "Stream",
        &[
            "scene", "stream", "record", "camera", "studio", "vertical", "screenshot",
            "scissors", "flag", "eye", "eyeOff", "filter", "present", "blank", "stop", "streamOff", "upload", "gauge", "sign",
        ],
    ),
    (
        "Sound",
        &[
            "mic", "micOff", "sound", "soundOff", "volumeUp", "volumeDown", "headphones",
            "music", "levels", "sliders",
        ],
    ),
    (
        "Apps",
        &[
            "app", "window", "tab", "globe", "file", "folder", "keyboard", "chat", "emoji",
            "text", "search", "share", "pointer", "move", "transform", "deselect", "magnet", "gamepad",
        ],
    ),
    (
        "Layout",
        &["grid", "left", "right", "next", "previous", "down", "switch", "pin", "plus", "snapLeft", "snapRight", "maximize", "fit", "screens", "desktop"],
    ),
    (
        "Work",
        &[
            "clock", "lock", "hand", "leave", "check", "edit", "copy", "paste", "save", "trash",
            "undo", "redo", "shield", "steps", "coffee", "hourglass", "list",
        ],
    ),
];

/// The icons of one group, in its order; every icon for an unknown group.
pub fn in_group(group: &str) -> Vec<(&'static str, &'static str)> {
    match GROUPS.iter().find(|(name, _)| *name == group) {
        Some((_, names)) => names.iter().map(|name| (*name, icon(name))).collect(),
        None => ICONS.to_vec(),
    }
}

/// The group an icon is in: where the picker opens for a key that has one.
pub fn group_of(name: &str) -> &'static str {
    GROUPS
        .iter()
        .find(|(_, names)| names.contains(&name))
        .map(|(group, _)| *group)
        .unwrap_or(GROUPS[0].0)
}
