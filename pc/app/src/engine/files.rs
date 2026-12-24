//! Files and reports: decks out and in, backups, starting over, and the problem report.

use super::*;

impl Engine {
    /// Save the deck in use (or every deck) to a deck file. Gives the words to show.
    pub fn export_decks(
        &self,
        every: bool,
        to: &std::path::Path,
        password: &str,
    ) -> Result<String, String> {
        let settings = self.inner.hub.settings();
        let only = (!every).then_some(settings.active);
        let mut text = serde_json::to_string_pretty(&deck_core::share::export(&settings, only))
            .map_err(|error| error.to_string())?;
        text.push('\n');
        let bytes = if password.is_empty() {
            text.into_bytes()
        } else {
            crate::locked::lock(text.as_bytes(), password)?
        };
        store::write_whole_file(to, &bytes)
            .map_err(|error| format!("Couldn't save the file: {error}"))?;
        Ok(format!(
            "Saved {}",
            to.file_name().unwrap_or_default().to_string_lossy()
        ))
    }

    /// Report a problem (plan 10.5): the person's words, the versions and, if they want it,
    /// what the app noted, on the clipboard for the person to send themselves.
    pub fn copy_problem_report(&self, did: &str, happened: &str, with_log: bool) {
        let report = crate::report::text(did, happened, with_log, &self.inner.view.borrow());
        match self.inner.laptop.copy_text(&report) {
            Ok(()) => self.toast(true, "Report copied. Paste it where you ask for help."),
            Err(problem) => self.toast(false, problem),
        }
    }

    /// Home › Copy report (plan 10.3): what went wrong last time and "What happened", phone
    /// names hidden, on the clipboard for the person to send us themselves.
    pub fn copy_crash_report(&self) {
        let (crash, log) = {
            let view = self.inner.view.borrow();
            (view.crash.clone(), view.log.clone())
        };
        let Some(crash) = crash else { return };
        let report = crate::crash::report(&crash, &log);
        match self.inner.laptop.copy_text(&report) {
            Ok(()) => {
                self.forget_crash();
                self.toast(
                    true,
                    "Report copied. Send it to us: the contact is on the website",
                );
            }
            Err(words) => self.toast(false, words),
        }
    }

    /// Home › Not now: the error report is put away for good.
    pub fn forget_crash(&self) {
        crate::crash::forget(&self.inner.folder);
        self.change_view(|view| view.crash = None);
    }

    /// Save app logs (plan 6.74): "What happened" with phone names as stand-ins, locked
    /// when a password is given. Gives the words to show.
    pub fn save_logs(&self, to: &std::path::Path, password: &str) -> Result<String, String> {
        let log = self.inner.view.borrow().log.clone();
        let text = logs_text(&log);
        let bytes = if password.is_empty() {
            text.into_bytes()
        } else {
            crate::locked::lock(text.as_bytes(), password)?
        };
        store::write_whole_file(to, &bytes)
            .map_err(|error| format!("Couldn't save the logs: {error}"))?;
        Ok(format!(
            "Saved {}",
            to.file_name().unwrap_or_default().to_string_lossy()
        ))
    }

    /// Read a deck file, to show what's in it before anything is added.
    pub fn read_deck_file(
        &self,
        from: &std::path::Path,
        password: &str,
    ) -> Result<deck_core::share::Incoming, String> {
        let mut bytes =
            std::fs::read(from).map_err(|error| format!("Couldn't read the file: {error}"))?;
        if crate::locked::is_locked(&bytes) {
            if password.is_empty() {
                return Err("That file is locked: type its password first".into());
            }
            bytes = crate::locked::unlock(&bytes, password)?;
        }
        let name = from
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        deck_core::share::read_named(&bytes, &name, &self.inner.hub.settings())
    }

    /// Add the decks read from a file, after the person said yes.
    /// `turn_on`: the switched-off modules their keys need come on too, as the person chose.
    pub fn add_decks(
        &self,
        incoming: deck_core::share::Incoming,
        turn_on: bool,
    ) -> Result<String, String> {
        let mut settings = self.inner.hub.settings();
        let count = incoming.decks.len();
        deck_core::share::add(&mut settings, incoming, turn_on);
        self.save_settings(settings)?;
        Ok(if count == 1 {
            "Added 1 deck".into()
        } else {
            format!("Added {count} decks")
        })
    }

    /// Every backup, newest first.
    pub fn backups(&self) -> Vec<store::Backup> {
        store::backups(&self.inner.deck_path)
    }

    /// A copy kept until removed.
    pub fn back_up_now(&self) -> Result<(), String> {
        store::back_up(&self.inner.deck_path, &self.inner.hub.settings(), false)
            .map(|_| ())
            .map_err(|error| format!("Couldn't make a backup: {error}"))
    }

    /// Deletes one backup (plan 6.75a); the question was asked on screen.
    pub fn remove_backup(&self, backup: &std::path::Path) -> Result<(), String> {
        store::remove_backup(&self.inner.deck_path, backup)
            .map_err(|error| format!("Couldn't delete that backup: {error}"))
    }

    /// Put a backup's decks and settings back. What's here now is kept as a backup first.
    pub fn restore(&self, backup: &std::path::Path) -> Result<(), String> {
        let settings = store::read_backup(backup)?;
        self.back_up_now()?;
        self.save_settings(settings)
    }

    /// Start over: a fresh deck and no phones on this PC. The first-run questions come
    /// back. OBS and its settings are never touched.
    pub fn start_over(&self) -> Result<(), String> {
        let fresh = Settings {
            welcomed: false,
            ..Settings::default()
        };
        self.save_settings(fresh)?;
        self.hide_pairing();
        self.forget_all_phones();
        self.change_view(|view| view.log.clear());
        {
            let mut usage = lock(&self.inner.usage);
            *usage = deck_core::usage::Usage::default();
            let _ = std::fs::remove_file(self.folder().join(deck_core::usage::FILE));
            self.change_view(|view| view.usage = Arc::new(deck_core::usage::Usage::default()));
        }
        self.log("Started over", "A fresh deck, and no phones", "neutral");
        if self.inner.stand_in.is_none() && self.inner.view.borrow().obs.connected {
            self.set_up_from_obs(); // OBS is here already: Panic starts with its steps again
        }
        Ok(())
    }

    /// Change the test report, only while Settings › Test report is on (plan 8.14).
    /// Nothing in it leaves this PC.
    pub(super) fn in_report(&self, change: impl FnOnce(&mut deck_core::report::TestReport)) {
        if !self.inner.view.borrow().settings.test_report {
            return;
        }
        let now = {
            let mut report = lock(&self.inner.report);
            change(&mut report);
            Arc::new(report.clone())
        };
        self.change_view(|view| view.report = now);
    }

    /// Settings › Test report › Start again: every figure back to none.
    pub fn clear_report(&self) {
        *lock(&self.inner.report) = Default::default();
        lock(&self.inner.seen_phones).clear();
        self.change_view(|view| view.report = Default::default());
    }

    /// The report as a table for spikes/RESULTS.md, with this app's version and the time.
    pub fn report_text(&self) -> String {
        let made = format!(
            "{} {} · {}",
            deck_core::APP_NAME,
            deck_core::VERSION,
            chrono::Local::now().format("%-d %b %Y, %H:%M")
        );
        lock(&self.inner.report).text(&made)
    }

    /// Settings › Test report › Copy report: the table on the clipboard.
    pub fn copy_report(&self) {
        match self.inner.laptop.copy_text(&self.report_text()) {
            Ok(()) => self.toast(true, "Report copied. Paste it where you ask for help."),
            Err(problem) => self.toast(false, problem),
        }
    }

    /// Stats › Copy a report: the page's figures on the clipboard, to paste anywhere.
    /// Stats › Show on phones: the phone's Stats tool on every deck's row, or on none.
    pub fn show_stats_on_phones(&self, on: bool) {
        self.change_settings(|settings| {
            for profile in &mut settings.profiles {
                profile.hide_tabs.retain(|tab| tab != "stats");
                if !on {
                    profile.hide_tabs.push("stats".into());
                }
            }
        });
    }

    /// The tab shown says which figures: 0 Streaming, 1 Editing, 2 Meetings, 3 This PC.
    pub fn copy_stats(&self, tab: usize) {
        let view = self.inner.view.borrow();
        let report = if tab == 0 {
            crate::stats::stats(&view, chrono::Local::now()).report
        } else {
            crate::stats::pc_tab(&view, tab, chrono::Local::now()).report
        };
        drop(view);
        match self.inner.laptop.copy_text(&report) {
            Ok(()) => self.toast(true, "Report copied. Paste it wherever you ask for help."),
            Err(problem) => self.toast(false, problem),
        }
    }

    /// Mic Guard's warning answered "I meant it", "Pause" or "quiet": a dismissal.
    pub(super) fn count_dismissal(&self, message: &serde_json::Value) {
        let answer = message["answer"].as_str().unwrap_or_default();
        if message["type"] == "mic_guard" && matches!(answer, "meant_it" | "pause" | "quiet") {
            self.in_report(|report| report.dismissed += 1);
        }
    }

    /// Every 10 seconds while the test report is on: this app's CPU and memory.
    pub(super) async fn measure_myself(self) {
        let mut stop = self.inner.stop.subscribe();
        let mut before: Option<(u64, Instant)> = None;
        loop {
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(10)) => {}
                _ = stop.changed() => return,
            }
            if !self.inner.view.borrow().settings.test_report {
                before = None;
                continue;
            }
            let laptop = self.inner.laptop.clone();
            let Ok(Some((cpu_ms, bytes, processors))) =
                tokio::task::spawn_blocking(move || laptop.own_usage()).await
            else {
                continue;
            };
            let now = Instant::now();
            if let Some((was, at)) = before {
                let wall = now.duration_since(at).as_millis() as u64;
                let cpu =
                    deck_core::report::cpu_percent(cpu_ms.saturating_sub(was), wall, processors);
                let mb = (bytes / (1024 * 1024)) as u32;
                self.in_report(|report| report.usage(cpu, mb));
            }
            before = Some((cpu_ms, now));
        }
    }
}
