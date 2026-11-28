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
    if modifiers & (CTRL | ALT | WIN) == 0 {
        return Err(format!("{keys} needs Ctrl, Alt or Win"));
    }
    Ok(Combo { modifiers, key })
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
    fn typing_is_never_taken_over() {
        assert!(parse("P").is_err());
        assert!(parse("Shift+P").is_err());
        assert!(parse("Ctrl+Alt").is_err());
        assert!(parse("Ctrl+P+Q").is_err());
        assert!(parse("Ctrl+Space").is_err());
    }
}
