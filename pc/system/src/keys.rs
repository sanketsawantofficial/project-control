//! Shortcut names, such as "Ctrl+Alt+P", read into what Windows asks for. Plain Rust,
//! tested on any computer.

/// Modifier bits, as Windows' RegisterHotKey takes them.
pub const ALT: u32 = 0x0001;
pub const CTRL: u32 = 0x0002;
pub const SHIFT: u32 = 0x0004;
pub const WIN: u32 = 0x0008;

/// One shortcut: modifier bits and the key's virtual-key code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Combo {
    pub modifiers: u32,
    pub key: u32,
}

/// "Ctrl+Alt+P" → Ctrl and Alt with P. A shortcut needs at least one of Ctrl, Alt or
/// Win, so typing is never taken over; Shift alone isn't enough.
pub fn parse(keys: &str) -> Result<Combo, String> {
    let mut modifiers = 0;
    let mut key = None;
    for part in keys.split('+').map(str::trim) {
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => modifiers |= CTRL,
            "alt" => modifiers |= ALT,
            "shift" => modifiers |= SHIFT,
            "win" => modifiers |= WIN,
            _ if key.is_some() => return Err(format!("{keys} has more than one key")),
            _ => key = Some(virtual_key(part).ok_or_else(|| format!("{part} isn't a key"))?),
        }
    }
    let key = key.ok_or_else(|| format!("{keys} has no key"))?;
    // F13 to F24 are on no typing keyboard: macro pads send them, so they may stand alone
    if modifiers & (CTRL | ALT | WIN) == 0 && !(F13..=F24).contains(&key) {
        return Err(format!("{keys} needs Ctrl, Alt or Win"));
    }
    Ok(Combo { modifiers, key })
}

const F13: u32 = 0x7C;
const F24: u32 = 0x87;

/// A shortcut written the one way the app shows it: "ctrl + alt + p" is "Ctrl+Alt+P".
pub fn name(keys: &str) -> Result<String, String> {
    let combo = parse(keys)?;
    let mut parts: Vec<String> = [(CTRL, "Ctrl"), (ALT, "Alt"), (SHIFT, "Shift"), (WIN, "Win")]
        .iter()
        .filter(|(bit, _)| combo.modifiers & bit != 0)
        .map(|(_, word)| word.to_string())
        .collect();
    parts.push(match combo.key {
        0x70..=0x87 => format!("F{}", combo.key - 0x6F),
        key => char::from_u32(key).map(String::from).unwrap_or_default(),
    });
    Ok(parts.join("+"))
}

/// A letter, a digit or F1 to F24, as Windows numbers them.
fn virtual_key(name: &str) -> Option<u32> {
    let upper = name.to_ascii_uppercase();
    let mut chars = upper.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii_alphanumeric() => Some(c as u32),
        (Some('F'), Some(_)) => match upper[1..].parse::<u32>() {
            Ok(n @ 1..=24) => Some(0x6F + n),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panic_s_keys_are_read() {
        assert_eq!(
            parse("Ctrl+Alt+P"),
            Ok(Combo {
                modifiers: CTRL | ALT,
                key: 'P' as u32
            })
        );
        assert_eq!(parse("ctrl + alt + p"), parse("Ctrl+Alt+P"));
    }

    #[test]
    fn function_keys_and_digits() {
        assert_eq!(parse("Alt+F9").unwrap().key, 0x78);
        assert_eq!(parse("Ctrl+Shift+1").unwrap().key, '1' as u32);
        assert!(parse("Ctrl+F25").is_err());
    }

    #[test]
    fn a_shortcut_is_written_one_way() {
        assert_eq!(name("ctrl + alt + p").unwrap(), "Ctrl+Alt+P");
        assert_eq!(name("shift+win+ctrl+1").unwrap(), "Ctrl+Shift+Win+1");
        assert_eq!(name("alt+f9").unwrap(), "Alt+F9");
        assert_eq!(
            name("F13").unwrap(),
            "F13",
            "a macro pad's key stands alone"
        );
        assert!(name("F12").is_err(), "F12 is on every keyboard");
    }

    #[test]
    fn typing_is_never_taken_over() {
        assert!(parse("P").is_err());
        assert!(parse("Shift+P").is_err());
        assert!(parse("Ctrl+Alt").is_err());
        assert!(parse("Ctrl+P+Q").is_err());
        assert!(parse("Ctrl+Space").is_err());
    }
}

/// Windows' virtual-key codes for the names a key's shortcut can use: "ctrl+shift+m", "alt+tab", "f9".
const NAMED: [(&str, u32); 45] = [
    ("ctrl", 0x11),
    ("control", 0x11),
    ("shift", 0x10),
    ("alt", 0x12),
    ("win", 0x5B),
    ("enter", 0x0D),
    ("return", 0x0D),
    ("space", 0x20),
    ("tab", 0x09),
    ("esc", 0x1B),
    ("escape", 0x1B),
    ("backspace", 0x08),
    ("delete", 0x2E),
    ("del", 0x2E),
    ("insert", 0x2D),
    ("home", 0x24),
    ("end", 0x23),
    ("pageup", 0x21),
    ("pagedown", 0x22),
    ("up", 0x26),
    ("down", 0x28),
    ("left", 0x25),
    ("right", 0x27),
    ("printscreen", 0x2C),
    ("pause", 0x13),
    ("numlock", 0x90),
    ("scrolllock", 0x91),
    ("minus", 0xBD),
    ("plus", 0xBB),
    ("comma", 0xBC),
    ("period", 0xBE),
    ("backslash", 0xDC),
    ("slash", 0xBF),
    ("semicolon", 0xBA),
    ("openbracket", 0xDB),
    ("closebracket", 0xDD),
    ("grave", 0xC0),
    ("quote", 0xDE),
    ("play_pause", 0xB3),
    ("stop", 0xB2),
    ("next", 0xB0),
    ("previous", 0xB1),
    ("volume_up", 0xAF),
    ("volume_down", 0xAE),
    ("volume_mute", 0xAD),
];

/// The media keys a "media" action can press, by the names the deck file uses.
pub fn media_key(name: &str) -> Option<u32> {
    match name {
        "play_pause" | "stop" | "next" | "previous" | "volume_up" | "volume_down"
        | "volume_mute" => NAMED
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, code)| *code),
        _ => None,
    }
}

const MODIFIER_CODES: [u32; 4] = [0x10, 0x11, 0x12, 0x5B];

/// A key's shortcut, read into the keys to press in order, as the current app reads it.
/// The words are what the phone shows.
pub fn press_order(text: &str) -> Result<Vec<u32>, String> {
    let codes = hold_order(text)?;
    if codes.iter().all(|c| MODIFIER_CODES.contains(c)) {
        return Err("A shortcut needs a key besides Ctrl, Shift, Alt or Win.".into());
    }
    Ok(codes)
}

/// The same for keys that are held down, where Shift or Ctrl alone is fine: a macro's Hold
/// keys down step, and a Hold a shortcut key.
pub fn hold_order(text: &str) -> Result<Vec<u32>, String> {
    let parts: Vec<String> = text.split('+').map(|p| p.trim().to_lowercase()).collect();
    if parts.iter().any(String::is_empty) {
        return Err(format!(
            "'{text}' isn't a shortcut. Write it like ctrl+shift+m."
        ));
    }
    let mut codes = Vec::new();
    for part in &parts {
        let named = NAMED[..38].iter().find(|(n, _)| n == part).map(|(_, c)| *c);
        let function = part
            .strip_prefix('f')
            .and_then(|n| n.parse::<u32>().ok())
            .filter(|n| (1..=24).contains(n))
            .map(|n| 0x6F + n);
        let number_pad = part
            .strip_prefix("num")
            .and_then(|n| n.parse::<u32>().ok())
            .filter(|n| *n <= 9)
            .map(|n| 0x60 + n);
        let plain = (part.len() == 1)
            .then(|| part.chars().next().unwrap())
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_uppercase() as u32);
        match named.or(function).or(number_pad).or(plain) {
            Some(code) => codes.push(code),
            None => return Err(format!("The shortcut key '{part}' isn't one we know.")),
        }
    }
    let mut seen = codes.clone();
    seen.sort_unstable();
    seen.dedup();
    if seen.len() != codes.len() {
        return Err(format!("'{text}' names the same key twice."));
    }
    Ok(codes)
}

#[cfg(test)]
mod press_tests {
    use super::*;

    #[test]
    fn shortcuts_read_as_the_current_app_reads_them() {
        assert_eq!(
            press_order("ctrl+shift+m"),
            Ok(vec![0x11, 0x10, 'M' as u32])
        );
        assert_eq!(press_order("alt+tab"), Ok(vec![0x12, 0x09]));
        assert_eq!(press_order("backslash"), Ok(vec![0xDC]));
        assert_eq!(press_order("F9"), Ok(vec![0x78]));
        assert_eq!(press_order("num5"), Ok(vec![0x65]));
    }

    #[test]
    fn shift_alone_can_be_held_but_not_pressed() {
        assert_eq!(hold_order("shift"), Ok(vec![0x10]));
        assert_eq!(hold_order("ctrl+alt"), Ok(vec![0x11, 0x12]));
        assert_eq!(hold_order("space"), Ok(vec![0x20]));
        assert!(press_order("shift").is_err());
        assert!(hold_order("banana").is_err());
    }

    #[test]
    fn mistakes_are_named() {
        assert!(press_order("ctrl+")
            .unwrap_err()
            .contains("isn't a shortcut"));
        assert!(press_order("ctrl+banana").unwrap_err().contains("'banana'"));
        assert!(press_order("ctrl+shift").unwrap_err().contains("besides"));
        assert!(press_order("a+a").unwrap_err().contains("twice"));
        assert!(
            press_order("play_pause").is_err(),
            "media keys go through media()"
        );
    }

    #[test]
    fn media_keys() {
        assert_eq!(media_key("play_pause"), Some(0xB3));
        assert_eq!(media_key("stop"), Some(0xB2));
        assert_eq!(media_key("volume_mute"), Some(0xAD));
        assert_eq!(media_key("ctrl"), None);
    }
}
