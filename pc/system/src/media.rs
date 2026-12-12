//! The song playing now, from Windows' own media controls (the box Windows shows over
//! the volume): its title and artist, for Now playing keys (plan 6.49). Any player that
//! tells Windows counts: Spotify, a browser, the Media Player. Read only; nothing leaves
//! the PC.

/// Title and artist of the song playing now. None: nothing plays, or not on Windows.
pub fn now_playing() -> Option<(String, String)> {
    #[cfg(windows)]
    {
        on_windows::now_playing()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// A song's words, trimmed; a song with no title doesn't count.
pub fn song(title: &str, artist: &str) -> Option<(String, String)> {
    let title = title.trim();
    if title.is_empty() {
        return None;
    }
    Some((title.to_string(), artist.trim().to_string()))
}

#[cfg(windows)]
mod on_windows {
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    };

    pub fn now_playing() -> Option<(String, String)> {
        let manager = Manager::RequestAsync().ok()?.join().ok()?;
        let session = manager.GetCurrentSession().ok()?;
        let status = session.GetPlaybackInfo().ok()?.PlaybackStatus().ok()?;
        if status != Status::Playing {
            return None;
        }
        let song = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
        let title = song.Title().ok()?.to_string();
        let artist = song.Artist().map(|a| a.to_string()).unwrap_or_default();
        super::song(&title, &artist)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_song_needs_a_title_and_is_trimmed() {
        assert_eq!(song("  ", "Riya"), None);
        assert_eq!(
            song(" Song ", " Riya "),
            Some(("Song".into(), "Riya".into()))
        );
        assert_eq!(song("Song", ""), Some(("Song".into(), String::new())));
    }
}
