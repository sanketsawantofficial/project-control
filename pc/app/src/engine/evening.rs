//! The evening and after it: the giveaway, chapters, clips, notes, and suggestions.

use super::*;

impl Engine {
    /// A giveaway changed: keep it on this PC (entries are saved as they come), and show it.
    pub(super) fn keep_giveaway(&self, giveaway: deck_core::giveaway::Giveaway) {
        let folder = self.inner.folder.join(deck_core::giveaway::FOLDER);
        if let Err(error) = deck_core::giveaway::save(&folder, &giveaway) {
            self.toast(false, format!("Couldn't keep the giveaway: {error}"));
        }
        self.change_view(|view| {
            view.giveaways
                .retain(|kept| kept.started != giveaway.started);
            view.giveaways.insert(0, giveaway);
            view.giveaways.truncate(deck_core::giveaway::KEEP);
        });
    }

    /// Streaming › Giveaway's buttons (plan 7.8): "start", "draw" or "end". The hub says
    /// what happened, as a key's toast does.
    pub fn giveaway_do(&self, what: &str) {
        let hub = &self.inner.hub;
        let outcome = match what {
            "start" => hub.start_giveaway(),
            "draw" => hub.draw_winner(),
            _ => hub.end_giveaway(),
        };
        self.toast(outcome.ok, outcome.text);
    }

    /// Spin to the end (Last one left): spin, wait for the wheel and the name that's out
    /// to show, and spin again, until someone wins, a spin fails, or Stop.
    pub fn giveaway_spin_to_end(&self) {
        let run = self.inner.spin_run.fetch_add(1, Ordering::SeqCst) + 1;
        self.change_view(|view| view.giveaway_auto = true);
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let still = |engine: &Engine| engine.inner.spin_run.load(Ordering::SeqCst) == run;
            while still(&engine) {
                if !engine.inner.hub.can_spin() {
                    tokio::time::sleep(Duration::from_millis(250)).await;
                    if engine.inner.hub.giveaway().is_none() {
                        break;
                    }
                    continue;
                }
                let outcome = engine.inner.hub.draw_winner();
                engine.toast(outcome.ok, outcome.text);
                let won = engine
                    .inner
                    .hub
                    .giveaway()
                    .and_then(|giveaway| giveaway.spin)
                    .is_some_and(|spin| spin.winner.is_some());
                if !outcome.ok || won {
                    break;
                }
                // The wheel turns, then shows who is out for a moment
                let seconds = engine.inner.hub.settings().giveaway_spin;
                tokio::time::sleep(Duration::from_secs(u64::from(seconds) + 4)).await;
            }
            if still(&engine) {
                engine.change_view(|view| view.giveaway_auto = false);
            }
        });
    }

    /// Stop Spin to the end: the spin under way finishes; no more follow.
    pub fn giveaway_stop_spinning(&self) {
        self.inner.spin_run.fetch_add(1, Ordering::SeqCst);
        self.change_view(|view| view.giveaway_auto = false);
    }

    /// Take a name out of the giveaway by hand.
    pub fn giveaway_remove(&self, name: &str, platform: &str) {
        if self.inner.hub.remove_entry(name, platform) {
            self.toast(true, format!("{name} removed from the giveaway"));
        }
    }

    /// Open the giveaway wheel's page in the browser, to see it before OBS does.
    pub fn giveaway_preview(&self, address: &str) {
        if let Err(problem) = self.inner.laptop.open_website(address) {
            self.toast(false, problem);
        }
    }

    /// Copy what to tell chat before a giveaway, or the winner's name.
    pub fn giveaway_copy(&self, text: &str, done: &str) {
        match self.inner.laptop.copy_text(text) {
            Ok(()) => self.toast(true, done.to_string()),
            Err(problem) => self.toast(false, problem),
        }
    }

    pub(super) fn recap_folder(&self) -> PathBuf {
        self.inner.folder.join(recap::FOLDER)
    }

    /// A stream's recap changed: keep it on this PC, and show it.
    pub(super) fn keep_recap(&self, recap: Recap) {
        if let Err(error) = recap::save(&self.recap_folder(), &recap) {
            self.toast(false, format!("Couldn't keep the stream's marks: {error}"));
        }
        self.change_view(|view| {
            view.recaps.retain(|kept| kept.started != recap.started);
            view.recaps.insert(0, recap);
            view.recaps
                .sort_by_key(|kept| std::cmp::Reverse(kept.started));
        });
    }

    /// Rename a mark of a stream, live or ended.
    pub fn rename_mark(&self, started: i64, index: usize, name: &str) -> Result<(), String> {
        if self.inner.hub.rename_mark(started, index, name) {
            return Ok(()); // the hub sends the renamed recap back
        }
        self.change_recap(started, |recap| {
            recap
                .rename(index, name)
                .then_some(())
                .ok_or("A mark needs a name".to_string())
        })
    }

    /// Leave a scene change out of a stream's chapters, or put it back (Home's and
    /// Chapters' bars): kept in that stream's file, so Copy and the list agree. Gives
    /// the scene's name, for the line that says so.
    pub fn leave_out_scene(
        &self,
        started: i64,
        vertical: bool,
        index: usize,
        out: bool,
    ) -> Result<String, String> {
        let scene = self
            .inner
            .view
            .borrow()
            .recaps
            .iter()
            .find(|kept| kept.started == started)
            .and_then(|kept| {
                let scenes = if vertical {
                    &kept.vertical
                } else {
                    &kept.scenes
                };
                scenes.get(index).map(|scene| scene.name.trim().to_string())
            })
            .ok_or("That scene isn't kept any more")?;
        let scene = if scene.is_empty() {
            "That scene".to_string()
        } else {
            scene
        };
        if self
            .inner
            .hub
            .leave_out_scene(started, vertical, index, out)
        {
            return Ok(scene); // the hub sends the changed recap back
        }
        self.change_recap(started, |recap| {
            recap.leave_out(vertical, index, out);
            Ok(())
        })?;
        Ok(scene)
    }

    /// Change a kept stream's recap, save its file and show it.
    pub(super) fn change_recap(
        &self,
        started: i64,
        change: impl FnOnce(&mut deck_core::recap::Recap) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut recap = self
            .inner
            .view
            .borrow()
            .recaps
            .iter()
            .find(|kept| kept.started == started)
            .cloned()
            .ok_or("That stream isn't kept any more")?;
        change(&mut recap)?;
        recap::save(&self.recap_folder(), &recap).map_err(|e| e.to_string())?;
        self.change_view(|view| {
            if let Some(kept) = view.recaps.iter_mut().find(|kept| kept.started == started) {
                *kept = recap;
            }
        });
        Ok(())
    }

    /// Put a snippet key's words on the clipboard, with {date}, {time} and {day} filled
    /// in (the command palette: its window is in front, so typing would land in it).
    pub fn copy_snippet(&self, key: &str) {
        let text = self
            .inner
            .view
            .borrow()
            .settings
            .profile()
            .every_key()
            .into_iter()
            .find(|found| found.id == key)
            .and_then(|found| match &found.body {
                deck_core::deck::Body::Steps(steps) => steps
                    .iter()
                    .find(|step| step.id == "text")
                    .and_then(|step| step.field("text"))
                    .map(str::to_string),
                deck_core::deck::Body::Folder(_) => None,
            });
        let Some(text) = text else {
            return self.toast(false, "That key isn't on this deck any more");
        };
        let filled = deck_core::runner::fill_in(&text, chrono::Local::now());
        match self.inner.laptop.copy_text(&filled) {
            Ok(()) => self.toast(true, "Snippet copied. Paste it with Ctrl+V."),
            Err(problem) => self.toast(false, problem),
        }
    }

    /// After the stream › Make it a key: add the key to the first page of the deck in
    /// use with room for it.
    pub fn make_key(&self, made: &deck_core::recap::Suggestion) {
        self.add_made_key(made);
    }

    /// Add a made key; the deck's and the key's ids once it's saved, for Undo.
    pub(super) fn add_made_key(
        &self,
        made: &deck_core::recap::Suggestion,
    ) -> Option<(String, String)> {
        let fields: Vec<(&str, &str)> = made
            .fields
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        let key = deck_core::deck::Key::new(
            &made.label,
            deck_core::deck::Action::new(made.action, &fields),
        );
        let mut settings = (*self.snapshot().settings).clone();
        let active = settings.active.min(settings.profiles.len() - 1);
        let room = settings.profiles[active]
            .pages
            .iter_mut()
            .find(|page| page.keys.len() < deck_core::deck::MAX_KEYS_PER_PAGE);
        let Some(page) = room else {
            self.toast(
                false,
                "This deck is full. Make room on the Deck page first.",
            );
            return None;
        };
        let page_name = page.name.clone();
        let added = (settings.profiles[active].id.clone(), key.id.clone());
        let deck_id = added.0.clone();
        if let Some(page) = settings
            .profiles
            .iter_mut()
            .find(|profile| profile.id == deck_id)
            .and_then(|profile| {
                profile
                    .pages
                    .iter_mut()
                    .find(|page| page.keys.len() < deck_core::deck::MAX_KEYS_PER_PAGE)
            })
        {
            page.keys.push(key);
        }
        match self.save_settings(settings) {
            Ok(()) => {
                self.toast(true, format!("Added {} to {page_name}.", made.label));
                Some(added)
            }
            Err(problem) => {
                self.toast(false, problem);
                None
            }
        }
    }

    /// Settings › Suggestions (final design, "Suggestions you control"): up to three now.
    pub fn suggestions(&self) -> Vec<deck_core::suggest::Offer> {
        let view = self.snapshot();
        deck_core::suggest::offers(
            &view.usage,
            &view.settings,
            view.recaps.first(),
            Self::today(),
            crate::words::live_any(&view.state),
        )
    }

    /// Take a suggestion: it does its one thing, which goes at the top of the done list
    /// with its Undo.
    pub fn take_suggestion(&self, index: usize) {
        let Some(offer) = self.suggestions().into_iter().nth(index) else {
            return;
        };
        let done = if let Some(found) = offer.favourites {
            let view = self.snapshot();
            let Some(profile) = view.settings.profiles.iter().find(|p| p.id == found.deck) else {
                return;
            };
            let before = deck_core::suggest::first_page_order(profile);
            let names: Vec<&str> = found.keys.iter().map(|(_, label)| label.as_str()).collect();
            self.move_favourites();
            deck_core::suggest::Done {
                words: format!("Put {} first", names.join(", ")),
                undo: deck_core::suggest::Undo::Order {
                    deck: found.deck.clone(),
                    keys: before,
                },
            }
        } else if let Some(made) = offer.key {
            let Some((deck, key)) = self.add_made_key(&made) else {
                return;
            };
            deck_core::suggest::Done {
                words: format!("Added a key for {}", made.label),
                undo: deck_core::suggest::Undo::Remove { deck, key },
            }
        } else {
            return;
        };
        self.change_usage(move |usage| deck_core::suggest::record(usage, done));
    }

    /// Never: that kind of suggestion doesn't come again.
    pub fn never_suggest(&self, kind: &str) {
        if deck_core::suggest::KINDS.contains(&kind) {
            let kind = kind.to_string();
            self.change_usage(move |usage| {
                usage.never.insert(kind);
            });
        }
    }

    /// Undo from the done list: what that suggestion did is put back, and it leaves the list.
    pub fn undo_suggestion(&self, index: usize) {
        let Some(done) = self.snapshot().usage.done.get(index).cloned() else {
            return;
        };
        let mut settings = (*self.snapshot().settings).clone();
        if !deck_core::suggest::undo(&mut settings, &done.undo) {
            self.toast(
                false,
                "That's already gone, so there's nothing to put back.",
            );
        } else if let Err(problem) = self.save_settings(settings) {
            return self.toast(false, problem);
        } else {
            self.toast(true, format!("Put back: {}.", done.words));
        }
        self.change_usage(move |usage| {
            if usage.done.get(index) == Some(&done) {
                usage.done.remove(index);
            }
        });
    }

    /// Learn from how I use the app: off deletes what was learned, and nothing is counted
    /// until it's on again.
    pub fn set_learning(&self, on: bool) {
        self.change_settings(|settings| settings.suggestions_off = !on);
        if !on {
            self.forget_counts();
        }
    }

    /// After the stream › Next time: keep the note for the next check (empty clears it).
    pub fn set_next_time(&self, note: &str) {
        let note: String = note
            .trim()
            .chars()
            .take(deck_core::deck::NOTE_MAX)
            .collect();
        self.change_settings(|settings| settings.next_time = note);
    }

    /// Put a stream's chapters on the clipboard, for the video's description: the
    /// horizontal stream's, or the vertical one's (plan 6.23).
    pub fn copy_chapters(&self, started: i64, vertical: bool) {
        let found = self
            .inner
            .view
            .borrow()
            .recaps
            .iter()
            .find(|kept| kept.started == started)
            .map(|recap| {
                if vertical {
                    recap.vertical_chapters().text()
                } else {
                    recap.chapters().text()
                }
            });
        match found.map(|text| self.inner.laptop.copy_text(&text)) {
            Some(Ok(())) => self.toast(
                true,
                "Chapters copied. Paste them into the video description.",
            ),
            Some(Err(problem)) => self.toast(false, problem),
            None => self.toast(false, "That stream isn't kept any more"),
        }
    }

    /// Put a stream's every scene change on the clipboard (plan 6.46).
    pub fn copy_scenes(&self, started: i64, vertical: bool) {
        let found = self
            .inner
            .view
            .borrow()
            .recaps
            .iter()
            .find(|kept| kept.started == started)
            .map(|recap| recap.scene_list(vertical));
        match found.map(|text| self.inner.laptop.copy_text(&text)) {
            Some(Ok(())) => self.toast(
                true,
                "Scene changes copied. Paste them into the video description.",
            ),
            Some(Err(problem)) => self.toast(false, problem),
            None => self.toast(false, "That stream isn't kept any more"),
        }
    }

    /// Open the folder of a clip OBS saved in a stream, with the clip picked.
    pub fn show_clip(&self, started: i64, index: usize) {
        let path = self
            .inner
            .view
            .borrow()
            .recaps
            .iter()
            .find(|kept| kept.started == started)
            .and_then(|recap| recap.clips.get(index))
            .map(|clip| clip.from.clone());
        // The vertical canvas's clips name no file
        if path.as_deref() == Some("") {
            self.toast(
                false,
                "The vertical plugin keeps its clips in its own folder",
            );
            return;
        }
        match path.map(|path| self.inner.laptop.show_file(&path)) {
            Some(Ok(())) => {}
            Some(Err(problem)) => self.toast(false, problem),
            None => self.toast(false, "That clip isn't kept any more"),
        }
    }
}
