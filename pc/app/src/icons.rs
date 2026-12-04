// The one list of key icons. The phone has the same list in
// phone/shared/.../ui/Icons.kt; tests/test_apps.py fails if the two differ.

//! The outline icons keys show, on a 24-unit grid, drawn with round 1.8 px lines:
//! the same set as the phone's.

/// Every icon: its name, and its path.
pub static ICONS: &[(&str, &str)] = &[
    ("app", "M4 4h16v16H4z M4 9h16"),
    ("blank", "M3 4h18v12H3z M7 8h10v4H7z"),
    ("camera", "M3 7h12v10H3z M15 10l6-3v10l-6-3"),
    ("chat", "M4 5h16v11H9l-5 4z"),
    ("check", "M5 12.5l4.5 4.5L19 7.5"),
    ("clock", "M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0 M12 7v5l3 2"),
    ("copy", "M8 8h12v12H8z M4 16V4h12"),
    ("down", "M6 9l6 6 6-6"),
    ("edit", "M4 20h4L19 9l-4-4L4 16z M13.5 6.5l4 4"),
    ("emoji", "M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0 M9 10h.01 M15 10h.01 M8 15c2 2 6 2 8 0"),
    ("eye", "M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0"),
    ("eyeOff", "M3 3l18 18 M10.6 5.1A10 10 0 0 1 12 5c6 0 10 7 10 7a17 17 0 0 1-3.2 3.9 M6.6 6.6C3.9 8.4 2 12 2 12s4 7 10 7a9.6 9.6 0 0 0 4.4-1.1 M9.9 9.9a3 3 0 0 0 4.2 4.2"),
    ("file", "M6 3h8l4 4v14H6z M14 3v4h4"),
    ("filter", "M4 5h16l-6 7v6l-4 2v-8z"),
    ("flag", "M5 21V4 M5 4h11l-2 4 2 4H5"),
    ("folder", "M3 6h6l2 2h10v11H3z"),
    ("globe", "M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0 M3 12h18 M12 3c3 3 3 15 0 18 M12 3c-3 3-3 15 0 18"),
    ("grid", "M4 4h7v7H4z M13 4h7v7h-7z M4 13h7v7H4z M13 13h7v7h-7z"),
    ("hand", "M8 13V6a1.5 1.5 0 0 1 3 0v5 M11 11V4.5a1.5 1.5 0 0 1 3 0V11 M14 11V6a1.5 1.5 0 0 1 3 0v7 M17 12a1.5 1.5 0 0 1 3 0v2a7 7 0 0 1-7 7h-1a7 7 0 0 1-6-3.4L4 14a1.5 1.5 0 0 1 2.6-1.5L8 14"),
    ("headphones", "M4 18v-5a8 8 0 0 1 16 0v5 M4 15h3v5H4z M17 15h3v5h-3z"),
    ("keyboard", "M2 6h20v12H2z M6 10h1 M10 10h1 M14 10h1 M18 10h1 M7 14h10"),
    ("leave", "M3 14c5-5 13-5 18 0l-2.5 2.5-3-1.5v-2.5c-2-.7-5-.7-7 0V15l-3 1.5z"),
    ("left", "M15 6l-6 6 6 6"),
    ("levels", "M4 21v-7 M4 10V3 M12 21v-9 M12 8V3 M20 21v-5 M20 12V3 M1 14h6 M9 8h6 M17 16h6"),
    ("lock", "M6 11h12v10H6z M8 11V7a4 4 0 0 1 8 0v4"),
    ("mic", "M12 3a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3z M5 11a7 7 0 0 0 14 0 M12 18v3"),
    ("micOff", "M12 3a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3z M5 11a7 7 0 0 0 14 0 M12 18v3 M3 3l18 18"),
    ("music", "M9 18V5l12-2v13 M3 18a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M15 16a3 3 0 1 0 6 0a3 3 0 1 0-6 0"),
    ("next", "M9 6l6 6-6 6"),
    ("paste", "M9 3h6v3H9z M7 5H5v16h14V5h-2"),
    ("pin", "M9 3h6 M10 3v6l-3 4h10l-3-4V3 M12 13v8"),
    ("plus", "M12 5v14 M5 12h14"),
    ("present", "M3 4h18v12H3z M12 16v5 M9 21h6"),
    ("previous", "M15 6l-6 6 6 6"),
    ("record", "M5 12a7 7 0 1 0 14 0a7 7 0 1 0-14 0 M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0"),
    ("redo", "M15 14l5-5-5-5 M20 9H9a5 5 0 0 0 0 10h3"),
    ("right", "M9 6l6 6-6 6"),
    ("save", "M5 4h11l3 3v13H5z M8 4v5h7V4 M8 14h8v6H8z"),
    ("scene", "M3 5h18v12H3z M8 21h8 M12 17v4"),
    ("scissors", "M3 6a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M3 18a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M8.6 7.6L20 18 M8.6 16.4L20 6"),
    ("screenshot", "M4 8V4h4 M16 4h4v4 M20 16v4h-4 M8 20H4v-4 M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0"),
    ("search", "M5 11a6 6 0 1 0 12 0a6 6 0 1 0-12 0 M15.5 15.5L20 20"),
    ("share", "M4 12v7h16v-7 M12 3v12 M7 8l5-5 5 5"),
    ("shield", "M12 3l8 3v6c0 5-3.5 8-8 9c-4.5-1-8-4-8-9V6z"),
    ("sliders", "M4 6h9 M17 6h3 M13 4v4 M4 12h3 M11 12h9 M7 10v4 M4 18h11 M19 18h1 M15 16v4"),
    ("sound", "M4 9h4l5-4v14l-5-4H4z M16 9a4 4 0 0 1 0 6 M18.5 6.5a8 8 0 0 1 0 11"),
    ("soundOff", "M4 9h4l5-4v14l-5-4H4z M16 9a4 4 0 0 1 0 6 M18.5 6.5a8 8 0 0 1 0 11 M3 3l18 18"),
    ("steps", "M13 2L4 14h7l-1 8 9-12h-7z"),
    ("stop", "M7 7h10v10H7z M12 2a10 10 0 1 0 0 20a10 10 0 1 0 0-20"),
    ("stream", "M10 12a2 2 0 1 0 4 0a2 2 0 1 0-4 0 M7.8 7.8a6 6 0 0 0 0 8.4 M16.2 7.8a6 6 0 0 1 0 8.4 M4.9 4.9a10 10 0 0 0 0 14.2 M19.1 4.9a10 10 0 0 1 0 14.2"),
    ("studio", "M2 6h9v9H2z M13 6h9v9h-9z M7 19h10"),
    ("switch", "M7 7h13 M16 3l4 4-4 4 M17 17H4 M8 13l-4 4 4 4"),
    ("tab", "M3 8h7l2-3h9v14H3z"),
    ("text", "M4 6h16 M12 6v13 M8 19h8"),
    ("trash", "M4 7h16 M10 11v6 M14 11v6 M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12 M9 7V4h6v3"),
    ("undo", "M9 14L4 9l5-5 M4 9h11a5 5 0 0 1 0 10h-3"),
    ("vertical", "M8 2h8a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1z M10 6h4 M10 18h4"),
    ("volumeDown", "M4 9h4l5-4v14l-5-4H4z M15 12h5"),
    ("volumeUp", "M4 9h4l5-4v14l-5-4H4z M17 9v6 M14 12h6"),
    ("window", "M3 5h18v14H3z M3 9h18"),
];

/// The path of the icon with this name, or the plain app icon when there is none.
pub fn icon(name: &str) -> &'static str {
    ICONS
        .iter()
        .find(|(icon, _)| *icon == name)
        .or_else(|| ICONS.iter().find(|(icon, _)| *icon == "app"))
        .map(|(_, path)| *path)
        .unwrap_or_default()
}

/// The icon picker's groups, in order: every icon is in exactly one.
pub static GROUPS: &[(&str, &[&str])] = &[
    (
        "Stream",
        &[
            "scene", "stream", "record", "camera", "studio", "vertical", "screenshot",
            "scissors", "flag", "eye", "eyeOff", "filter", "present", "blank", "stop",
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
            "text", "search", "share",
        ],
    ),
    (
        "Layout",
        &["grid", "left", "right", "next", "previous", "down", "switch", "pin", "plus"],
    ),
    (
        "Work",
        &[
            "clock", "lock", "hand", "leave", "check", "edit", "copy", "paste", "save", "trash",
            "undo", "redo", "shield", "steps",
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
