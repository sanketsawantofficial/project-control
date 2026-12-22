//! How this PC writes the time: 21:30 or 9:30 PM, from Windows' own short time format
//! (Settings › Time & language › Region), so the app's times match the taskbar's.

/// Whether a Windows time format ("HH:mm", "h:mm tt") is a 24-hour one. Words inside single
/// quotes are printed as they are, so an "h" in them says nothing. `None` with no hour in it.
pub fn is_twenty_four(format: &str) -> Option<bool> {
    let mut quoted = false;
    for letter in format.chars() {
        match letter {
            '\'' => quoted = !quoted,
            'H' if !quoted => return Some(true),
            'h' if !quoted => return Some(false),
            _ => {}
        }
    }
    None
}

/// Ask Windows. `None` when it doesn't say.
#[cfg(windows)]
pub fn twenty_four_hours() -> Option<bool> {
    use windows::core::PCWSTR;
    use windows::Win32::Globalization::GetLocaleInfoEx;

    /// LOCALE_SSHORTTIME: the time format without seconds, with the person's own changes.
    const SHORT_TIME: u32 = 0x79;
    let mut words = [0u16; 80];
    // SAFETY: no name means this user's own locale; Windows writes at most the length of the
    // buffer it is given, which lives on this stack for the call.
    let written = unsafe { GetLocaleInfoEx(PCWSTR::null(), SHORT_TIME, Some(&mut words)) };
    let written = usize::try_from(written).ok()?;
    is_twenty_four(&String::from_utf16_lossy(words.get(..written)?))
}

/// Not Windows: nothing to ask (the tests, and the stand-in builds).
#[cfg(not(windows))]
pub fn twenty_four_hours() -> Option<bool> {
    None
}

#[cfg(test)]
mod tests {
    use super::is_twenty_four;

    #[test]
    fn a_time_format_says_which_clock_it_is() {
        assert_eq!(is_twenty_four("HH:mm"), Some(true));
        assert_eq!(is_twenty_four("H.mm"), Some(true));
        assert_eq!(is_twenty_four("h:mm tt"), Some(false));
        assert_eq!(is_twenty_four("tt hh:mm"), Some(false));
        assert_eq!(is_twenty_four("'klokka' HH.mm"), Some(true));
        assert_eq!(is_twenty_four("'h' HH"), Some(true));
        assert_eq!(is_twenty_four(""), None);
    }
}
