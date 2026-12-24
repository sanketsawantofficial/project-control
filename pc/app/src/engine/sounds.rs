//! The window's sound board: adding, naming, trimming and moving sounds, and where they play.

use super::*;

impl Engine {
    /// Show the board as it is now.
    pub fn refresh_sounds(&self) {
        let board = self.inner.hub.with_sounds(|library| {
            (
                library.sounds.clone(),
                library.master,
                library.both,
                library.pads,
                library.duck,
            )
        });
        if let Some((rows, master, both, pads, duck)) = board {
            self.change_view(|view| {
                view.sounds = rows;
                view.sounds_master = master;
                view.sounds_both = both;
                view.sounds_pads = pads;
                view.sounds_duck = duck;
            });
        }
    }

    /// Add the person's own sound file.
    /// Add a sound file under `named`, or under the file's own name when that is empty.
    pub fn add_sound(&self, file: &std::path::Path, named: &str) -> Result<String, String> {
        let data = std::fs::read(file).map_err(|_| "Couldn't read that file".to_string())?;
        let original = file
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let kind = file
            .extension()
            .map(|kind| kind.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if deck_core::sounds::KINDS.contains(&kind.as_str()) && !deck_core::sounds::is_sound(file) {
            return Err(format!(
                "{} has no sound: save it again as MP3 or WAV",
                deck_core::sounds::short_name(&original)
            ));
        }
        if let Some(Some(same)) = self
            .inner
            .hub
            .change_sounds(|library| library.same_as(&data).map(|sound| sound.name.clone()))
        {
            return Err(format!("{original} is on your board already, as {same}"));
        }
        let added = self
            .inner
            .hub
            .change_sounds(|library| library.add(named, &original, &data))
            .ok_or("The sound board isn't open")??;
        self.refresh_sounds();
        Ok(added.name)
    }

    pub fn change_sound_volume(&self, id: &str, step: i64) {
        let _ = self.inner.hub.change_sounds(|library| {
            let now = library.get(id).map(|s| s.volume).unwrap_or(100);
            library.set_volume(id, (now + step) as f64)
        });
        self.refresh_sounds();
    }

    /// Rename a sound; phones get the new name at once, and the keys that play it too.
    pub fn rename_sound(&self, id: &str, name: &str) -> Result<(), String> {
        let names =
            |library: &deck_core::sounds::Library| library.get(id).map(|sound| sound.name.clone());
        let renamed = self.inner.hub.change_sounds(|library| {
            let was = names(library);
            library.rename(id, name).map(|()| (was, names(library)))
        });
        self.refresh_sounds();
        let renamed = renamed.unwrap_or_else(|| Err("Sounds aren't ready yet".into()))?;
        if let (Some(was), Some(now)) = renamed {
            let mut settings = (*self.snapshot().settings).clone();
            if was != now && settings.follow_rename("board.play", "sound", &was, &now) {
                self.save_settings(settings)?;
            }
        }
        Ok(())
    }

    pub fn change_sounds_master(&self, step: i64) {
        let _ = self
            .inner
            .hub
            .change_sounds(|library| library.set_master((library.master + step) as f64));
        self.refresh_sounds();
    }

    /// Put a sound in a group (empty: none). Phones get the new board at once.
    pub fn set_sound_group(&self, id: &str, group: &str) {
        let _ = self
            .inner
            .hub
            .change_sounds(|library| library.set_group(id, group));
        self.refresh_sounds();
    }

    /// Show a sound on the phones, or leave it off.
    pub fn set_sound_hidden(&self, id: &str, hidden: bool) {
        let _ = self
            .inner
            .hub
            .change_sounds(|library| library.set_hidden(id, hidden));
        self.refresh_sounds();
    }

    /// Move a sound's start by `step` ms; it never passes the end.
    pub fn change_sound_start(&self, id: &str, step: i64) {
        let result = self.inner.hub.change_sounds(|library| {
            let sound = library
                .get(id)
                .ok_or_else(|| "That sound is gone".to_string())?;
            let start = (sound.start_ms as i64 + step).max(0) as u64;
            let end = sound.end_ms;
            library.set_trim(id, start, end)
        });
        if let Some(Err(problem)) = result {
            self.tell(false, problem);
        }
        self.refresh_sounds();
    }

    /// Step how long a sound plays through `SOUND_LENGTHS`: a few seconds from its
    /// start, or the whole sound. Negative is shorter.
    pub fn change_sound_length(&self, id: &str, step: i64) {
        let _ = self.inner.hub.change_sounds(|library| {
            let sound = library
                .get(id)
                .ok_or_else(|| "That sound is gone".to_string())?;
            let now = sound.plays_for_ms();
            let at = SOUND_LENGTHS.iter().position(|l| *l == now).unwrap_or(0) as i64;
            let next = SOUND_LENGTHS[(at + step).clamp(0, SOUND_LENGTHS.len() as i64 - 1) as usize];
            let start = sound.start_ms;
            library.set_trim(id, start, next.map(|ms| start + ms))
        });
        self.refresh_sounds();
    }

    /// Fade a sound in and out, or not.
    pub fn set_sound_fade(&self, id: &str, fade: bool) {
        let _ = self
            .inner
            .hub
            .change_sounds(|library| library.set_fade(id, fade));
        self.refresh_sounds();
    }

    /// Quieter music while a sound plays, or not.
    pub fn set_sounds_duck(&self, duck: bool) {
        let _ = self
            .inner
            .hub
            .change_sounds(|library| library.set_duck(duck));
        self.refresh_sounds();
    }

    /// Play both, or stop the first.
    pub fn set_sounds_both(&self, both: bool) {
        let _ = self
            .inner
            .hub
            .change_sounds(|library| library.set_both(both));
        self.refresh_sounds();
    }

    /// The page as pads or a list.
    pub fn set_sounds_pads(&self, pads: bool) {
        let _ = self
            .inner
            .hub
            .change_sounds(|library| library.set_pads(pads));
        self.refresh_sounds();
    }

    /// A sound to a new place in the list (plan 7.1)
    pub fn move_sound(&self, id: &str, to: usize) {
        let _ = self
            .inner
            .hub
            .change_sounds(|library| library.move_to(id, to));
        self.refresh_sounds();
    }

    pub fn remove_sound(&self, id: &str) {
        let _ = self.inner.hub.change_sounds(|library| library.remove(id));
        self.refresh_sounds();
    }

    /// Take sounds off the board so it can be undone: what to hand back to
    /// [`Engine::put_sounds_back`].
    pub fn take_sounds(
        &self,
        ids: &[String],
    ) -> Result<Vec<(usize, deck_core::sounds::Sound)>, String> {
        let taken = self
            .inner
            .hub
            .change_sounds(|library| library.take(ids))
            .unwrap_or_else(|| Err("There is no sound board".into()));
        self.refresh_sounds();
        taken
    }

    pub fn put_sounds_back(&self, taken: Vec<(usize, deck_core::sounds::Sound)>) {
        let back = self
            .inner
            .hub
            .change_sounds(|library| library.put_back(taken));
        self.refresh_sounds();
        if let Some(Err(problem)) = back {
            self.tell(false, problem);
        }
    }

    /// The moment to undo has passed: the removed sounds' files go.
    pub fn clear_taken_sounds(&self) {
        let _ = self.inner.hub.with_sounds(|library| library.clear_taken());
    }

    pub fn play_sound(&self, id: &str) {
        let engine = self.clone();
        let id = id.to_string();
        self.inner.runtime.spawn(async move {
            let outcome = engine.inner.hub.play_sound(&id).await;
            engine.tell(outcome.ok, outcome.text);
        });
    }

    pub fn listen_to_sound(&self, id: &str) {
        let engine = self.clone();
        let id = id.to_string();
        self.inner.runtime.spawn(async move {
            let outcome = engine.inner.hub.listen_to_sound(&id).await;
            engine.tell(outcome.ok, outcome.text);
        });
    }

    pub fn stop_sound(&self) {
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let outcome = engine.inner.hub.stop_sound().await;
            engine.tell(outcome.ok, outcome.text);
        });
    }

    /// Sounds › Where sounds play (final design): "stream", "mic" or "here". Into my mic
    /// looks for a virtual cable at once.
    pub fn set_sounds_where(&self, choice: &str) {
        self.change_settings(|settings| {
            settings.sounds_on_laptop = choice == "here";
            settings.sounds_into_mic = choice == "mic";
        });
        if choice == "mic" {
            self.check_cable();
        }
    }

    /// Look for a free virtual cable among the sound outputs OBS lists.
    pub fn check_cable(&self) {
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let found = engine
                .inner
                .hub
                .sound_outputs()
                .await
                .map(|outputs| deck_core::sounds::virtual_cable(&outputs));
            engine.change_view(|view| view.sound_cable = found);
        });
    }
}
