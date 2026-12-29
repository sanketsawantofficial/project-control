//! What goes on around the deck: apps, lights, the calendar, power, music and modes.

use super::*;

impl Engine {
    /// Settings › Other apps › Check (plan 9.8): OBS when it's in use, then every other
    /// app that's set up, each asked only things that change nothing.
    pub fn check_apps(&self) {
        if self.snapshot().checking_apps {
            return;
        }
        self.change_view(|view| view.checking_apps = true);
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let settings = engine.inner.hub.settings();
            let runner = &engine.inner.runner;
            let mut checks = Vec::new();
            if settings.use_obs {
                let safe = crate::setup::safe_scene(&settings);
                checks.push(runner.check_obs(safe.as_deref()).await);
            }
            checks.extend(runner.check_other_apps().await);
            // Call and chat apps (final design, Settings: other apps): open now or not, from
            // the programs Windows lists, and only those on this PC or open
            let laptop = engine.inner.laptop.clone();
            let (running, installed) = tokio::task::spawn_blocking(move || {
                (laptop.running_apps(), laptop.installed_apps())
            })
            .await
            .unwrap_or_default();
            checks.extend(crate::setup::call_app_checks(&running, &installed));
            if checks.is_empty() {
                checks.push(deck_core::runner::AppCheck {
                    name: "Nothing to check yet".into(),
                    ok: false,
                    words: "Type where an app is above, then press Check again".into(),
                });
            }
            engine.change_view(|view| {
                view.app_checks = checks;
                view.checking_apps = false;
            });
        });
    }

    /// Settings › Other apps › Philips Hue › Pair (plan 9.17): asks the bridge for a user
    /// name, which works only in the 30 seconds after its round button was pressed. The
    /// name is kept as Hue's token, on this PC only.
    pub fn pair_hue(&self) {
        if self.snapshot().pairing_hue {
            return;
        }
        let Some(at) = self.inner.hub.settings().connections.get("hue").cloned() else {
            self.toast(false, "Type where the Hue Bridge is first");
            return;
        };
        let app = deck_apps::App {
            token: false,
            ..*deck_apps::app("hue").expect("Hue is an app")
        };
        let at = match deck_apps::Connection::read(&app, &at, "") {
            Ok(at) => at,
            Err(problem) => return self.toast(false, problem),
        };
        self.change_view(|view| view.pairing_hue = true);
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let said = deck_apps::hue::pair(&at).await;
            engine.change_view(|view| view.pairing_hue = false);
            match said {
                Ok(user) => {
                    engine.change_settings(|settings| {
                        settings.connections.insert("hue.token".into(), user);
                    });
                    engine.toast(true, "Paired with the Hue Bridge");
                }
                // "isn't open": about reaching it, so it's named first
                Err(problem) if problem.starts_with(|c: char| c.is_lowercase()) => {
                    engine.toast(false, format!("The Hue Bridge {problem}"));
                }
                Err(problem) => engine.toast(false, problem),
            }
        });
    }

    /// The Start menu's apps and games, for an app key's list. Read on this PC only.
    pub fn fetch_apps(&self) {
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let laptop = engine.inner.laptop.clone();
            let apps = tokio::task::spawn_blocking(move || laptop.installed_apps())
                .await
                .unwrap_or_default();
            engine.change_view(|view| view.apps = apps);
        });
    }

    /// Programs with a window open now, for "Comes up by itself" to offer (plan 6.100).
    /// Only their file names, read on this PC.
    pub fn fetch_running(&self) {
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let laptop = engine.inner.laptop.clone();
            let mut running = tokio::task::spawn_blocking(move || laptop.running_apps())
                .await
                .unwrap_or_default();
            running.sort_by_key(|name| name.to_lowercase());
            running.dedup_by_key(|name| name.to_lowercase());
            engine.change_view(|view| view.running = running);
        });
    }

    /// A picture the person picked, made key-sized and kept: the key's new icon.
    pub fn add_picture(&self, file: &Path) -> Result<String, String> {
        deck_core::pictures::add_file(self.folder(), file)
    }

    /// A ready-made picture (plan 6.26) in the accent colour, kept like a picked one.
    pub fn ready_picture(&self, id: &str) -> Result<String, String> {
        let settings = self.snapshot().settings;
        let colour =
            crate::looks::accent_for(&settings.accent, settings.accent_hue, settings.accent_light)
                .0
                .accent;
        let (width, height, rgba) = deck_core::pictures::ready_made_pixels(id, colour)
            .ok_or("That picture isn't one of ours")?;
        deck_core::pictures::add_pixels(self.folder(), width, height, rgba)
    }

    /// The program's own icon, kept as a key picture: the app key's icon. `None` when
    /// Windows has none for it.
    pub fn program_icon(&self, path: &str) -> Option<String> {
        let (width, height, rgba) = self.inner.laptop.program_icon(path)?;
        deck_core::pictures::add_pixels(self.folder(), width, height, rgba).ok()
    }

    /// App keys made before keys had pictures (plan 7.2) take their program's own icon,
    /// once, so phones show the app's logo. Saved only when a key changed.
    pub fn give_app_keys_their_icons(&self) {
        let _ = self.try_change(|settings| {
            deck_core::deck::give_app_keys_their_icons(&mut settings.profiles, |path| {
                self.program_icon(path)
            });
            Ok(())
        });
    }

    /// The program a shortcut starts, as Windows reads it, for an app key.
    pub fn program_of_shortcut(&self, path: &str) -> Option<String> {
        self.inner.laptop.program_of_shortcut(path)
    }

    /// Saver on battery (final design): how the PC is powered and how it writes the time,
    /// every 30 seconds, and the
    /// call program open (Teams, Zoom) every 5, for Mic Guard's words and the tablet.
    pub(super) async fn follow_power(self) {
        let mut stop = self.inner.stop.subscribe();
        let mut looks: u64 = 0;
        loop {
            if looks.is_multiple_of(6) {
                let laptop = self.inner.laptop.clone();
                let (battery, clock) = tokio::task::spawn_blocking(move || {
                    (laptop.on_battery(), laptop.twenty_four_hours())
                })
                .await
                .unwrap_or_default();
                // Every time in the window follows this PC's clock (21:30 or 9:30 PM)
                if let Some(clock) = clock {
                    deck_core::times::follow(clock);
                }
                let seen = self.snapshot();
                if seen.on_battery != battery || clock.is_some_and(|clock| clock != seen.long_day) {
                    self.change_view(|view| {
                        view.on_battery = battery;
                        view.long_day = clock.unwrap_or(view.long_day);
                    });
                }
            }
            let laptop = self.inner.laptop.clone();
            let running = tokio::task::spawn_blocking(move || laptop.running_apps())
                .await
                .unwrap_or_default();
            self.inner.hub.set_call(deck_core::hub::call_app(&running));
            self.inner.hub.set_running(&running);
            looks += 1;
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(5)) => {}
                _ = stop.changed() => return,
            }
        }
    }

    /// Home's Lights card and light bar keys: while a Home has the card or the deck a
    /// light bar, and a light is set up, ask the lights how they are every 20 seconds.
    /// Nothing is asked otherwise.
    /// The card added or a light set up is read at once, not 20 seconds later.
    pub(super) async fn follow_lights(self) {
        let mut stop = self.inner.stop.subscribe();
        let mut seen: Option<(bool, Vec<String>)> = None;
        let mut read_at: Option<std::time::Instant> = None;
        loop {
            let settings = self.inner.hub.settings();
            let now = (
                lights_wanted(&settings) || self.inner.hub.has_light_bars(),
                settings
                    .connections
                    .iter()
                    .filter(|(name, _)| name.starts_with("hue") || name.starts_with("elgato"))
                    .map(|(name, at)| format!("{name}={at}"))
                    .collect(),
            );
            if seen.as_ref() != Some(&now)
                || read_at.is_none_or(|at| at.elapsed() >= Duration::from_secs(20))
            {
                self.read_lights().await;
                seen = Some(now);
                read_at = Some(std::time::Instant::now());
            }
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(2)) => {}
                _ = stop.changed() => return,
            }
        }
    }

    pub(super) async fn read_lights(&self) {
        // Home's Lights card, or a light bar key on the deck in use
        let wanted = lights_wanted(&self.inner.hub.settings()) || self.inner.hub.has_light_bars();
        let lights = if wanted && self.inner.hub.has_lights() {
            self.inner.hub.lights().await
        } else {
            Vec::new()
        };
        self.inner.hub.set_lights(lights.clone());
        if self.snapshot().lights != lights {
            self.change_view(|view| view.lights = lights);
        }
    }

    /// Your calendar (final design: Tomorrow on Home, the next call on a tablet): with a
    /// link set, read it every 15 minutes and at once when the link changes, on this PC
    /// only. The next call goes to the phones; nothing else of it does.
    pub(super) async fn follow_calendar(self) {
        let mut stop = self.inner.stop.subscribe();
        let mut seen: Option<String> = None;
        let mut read_at: Option<std::time::Instant> = None;
        let mut asked_now = self.inner.calendar_now.subscribe();
        loop {
            let link = self.inner.hub.settings().calendar_link.clone();
            let due = seen.as_deref() != Some(link.as_str())
                || read_at.is_none_or(|at| at.elapsed() >= Duration::from_secs(15 * 60))
                || *asked_now.borrow_and_update();
            if due {
                let new_link = seen.as_deref() != Some(link.as_str());
                self.read_calendar(&link, new_link).await;
                seen = Some(link);
                read_at = Some(std::time::Instant::now());
                self.inner.calendar_now.send_replace(false);
            }
            // The next call moves into and out of the 12 hours as time passes
            let view = self.snapshot();
            let call =
                deck_core::calendar::next_call(&view.calendar, chrono::Utc::now().timestamp())
                    .map(|event| (event.title.clone(), event.start));
            self.inner.hub.set_next_call(call);
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(5)) => {}
                _ = asked_now.changed() => {}
                _ = stop.changed() => return,
            }
        }
    }

    pub(super) async fn read_calendar(&self, link: &str, new_link: bool) {
        use deck_core::runner::Calendar;
        let runner = &self.inner.runner;
        if link.is_empty() {
            runner.set_calendar(Calendar::Off);
            if !self.snapshot().calendar.is_empty() || !self.snapshot().calendar_problem.is_empty()
            {
                self.change_view(|view| {
                    view.calendar.clear();
                    view.calendar_problem.clear();
                    view.calendar_read = 0;
                });
            }
            return;
        }
        // Another calendar, or the first: nothing of the old one is joined meanwhile
        if new_link {
            runner.set_calendar(Calendar::NotRead);
        }
        let laptop = self.inner.laptop.clone();
        let url = link.to_string();
        // Read off the async threads too: years of meetings take a moment on an old PC
        let (now, read) = tokio::task::spawn_blocking(move || {
            let text = laptop.fetch_calendar(&url);
            let now = chrono::Utc::now().timestamp();
            let read = text
                .map(|text| deck_core::calendar::read(&text, now - 3600, now + 2 * 86_400 + 3600));
            (now, read)
        })
        .await
        .unwrap_or_default();
        let read = read.unwrap_or_else(|| {
            Err("Couldn't read the calendar: check the link and that this PC is online".into())
        });
        if let Ok(events) = &read {
            runner.set_calendar(Calendar::Read(events.clone()));
        }
        self.change_view(|view| match read {
            Ok(events) => {
                view.calendar = events;
                view.calendar_problem.clear();
                view.calendar_read = now;
            }
            // Keep what was read last; say what went wrong
            Err(problem) => view.calendar_problem = problem,
        });
    }

    /// Settings' Read now: read the calendar at once.
    pub fn read_calendar_now(&self) {
        self.inner.calendar_now.send_replace(true);
    }

    /// A press on Home's Lights card: run it, say what the light said, then read the
    /// lights again so the card shows what they are now.
    pub fn light(&self, app: &str, room: &str, job: &str) {
        let engine = self.clone();
        let (app, room, job) = (app.to_string(), room.to_string(), job.to_string());
        self.inner.runtime.spawn(async move {
            let outcome = engine.inner.hub.light(&app, &room, &job).await;
            engine.tell(outcome.ok, outcome.text);
            engine.read_lights().await;
        });
    }

    /// While OBS is closed and Mic Guard is on (or its bar is open in Settings), read
    /// Windows' own mic five times a second: its level and mute, a number only. While OBS
    /// is open, OBS's meter and mute count instead (decisions, 3 December 2026).
    pub(super) async fn follow_windows_mic(self) {
        let mut stop = self.inner.stop.subscribe();
        let started = std::time::Instant::now();
        loop {
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_millis(200)) => {}
                _ = stop.changed() => return,
            }
            let hub = &self.inner.hub;
            hub.voice_tick();
            let showing = self.inner.watching_level.load(Ordering::Relaxed)
                && lock(&self.inner.obs).is_none();
            if !hub.wants_windows_mic() && !showing {
                continue;
            }
            let laptop = self.inner.laptop.clone();
            let reading = tokio::task::spawn_blocking(move || laptop.mic_meter())
                .await
                .ok()
                .flatten();
            hub.windows_mic(started.elapsed().as_secs_f64(), reading);
        }
    }

    /// Decks that come up by themselves: the program in front (its file name only), the
    /// stream going live, working hours. Once a second; nothing leaves the PC.
    pub(super) async fn switch_decks_by_themselves(self) {
        use chrono::{Datelike, Timelike};
        let mut stop = self.inner.stop.subscribe();
        let mut auto = deck_core::autoswitch::AutoSwitch::new();
        let mut watcher = deck_core::routines::Watcher::new();
        let mut ticks: u64 = 0;
        let checking_apps = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        loop {
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(1)) => {}
                _ = stop.changed() => return,
            }
            let hub = &self.inner.hub;
            let settings = hub.settings();
            let now = chrono::Local::now();
            let weekday = now.weekday().num_days_from_monday() as u8;
            let minute = now.hour() * 60 + now.minute();
            let live = hub.streaming();
            let mut switch = auto.live_changed(&settings, live);
            if switch.is_none() {
                switch = auto.hours_tick(&settings, weekday, minute);
            }
            // The program in front, read once for decks and routines alike
            use deck_core::routines::Watcher;
            let wants_front = deck_core::autoswitch::AutoSwitch::watches_apps(&settings)
                || Watcher::wants_front(&settings.routines)
                || (settings.modes_auto
                    && settings
                        .modes
                        .iter()
                        .any(|mode| matches!(mode.starts, deck_core::modes::Starts::Apps(_))));
            let front = if wants_front {
                let laptop = self.inner.laptop.clone();
                tokio::task::spawn_blocking(move || laptop.front_app())
                    .await
                    .unwrap_or_default()
            } else {
                String::new()
            };
            if switch.is_none() && deck_core::autoswitch::AutoSwitch::watches_apps(&settings) {
                switch = auto.front_changed(&settings, &front);
            }
            // The open programs, every 5 s and only while a program's deck is up
            if switch.is_none() && auto.waits_for_a_close() && ticks.is_multiple_of(5) {
                let laptop = self.inner.laptop.clone();
                let running = tokio::task::spawn_blocking(move || laptop.running_apps())
                    .await
                    .unwrap_or_default();
                switch = auto.open_now(&settings, &running);
            }
            // Routines (module 76). The running programs are read every 2 s, and only
            // when a routine waits for one to open: it costs more than the front one.
            ticks += 1;
            if !settings.routines.is_empty() {
                let running =
                    if Watcher::wants_running(&settings.routines) && ticks.is_multiple_of(2) {
                        let laptop = self.inner.laptop.clone();
                        tokio::task::spawn_blocking(move || laptop.running_apps())
                            .await
                            .ok()
                    } else {
                        None
                    };
                let phones = self
                    .snapshot()
                    .phones
                    .iter()
                    .filter(|phone| phone.connected)
                    .map(|phone| phone.id.clone())
                    .collect();
                let seen = deck_core::routines::Seen {
                    day: now.date_naive().num_days_from_ce() as i64,
                    minute,
                    weekday,
                    front: front.clone(),
                    running,
                    live,
                    recording: hub.recording(),
                    scene: hub.scene_on_air(),
                    phones,
                };
                let due = watcher.tick(&settings.routines, &seen);
                let waiting = watcher.waiting();
                if self.inner.view.borrow().waiting != waiting {
                    self.change_view(|view| view.waiting = waiting);
                }
                let mut run_now = Vec::new();
                for due in due {
                    if due.held {
                        let name = settings
                            .routines
                            .iter()
                            .find(|r| r.id == due.id)
                            .map(|r| r.name.clone())
                            .unwrap_or_default();
                        self.note_run(&name, &due.why, true, routines_words::WAITING);
                    } else {
                        run_now.push(due);
                    }
                }
                if !run_now.is_empty() {
                    // One after another: a second routine waits for the first to finish
                    let engine = self.clone();
                    self.inner.runtime.spawn(async move {
                        for due in run_now {
                            engine.run_routine_now(&due.id, &due.why).await;
                        }
                    });
                }
            }
            // Other streaming apps (plan 6.69): vMix and Streamlabs, asked every 5 s on
            // this PC, only once they're set up in Settings › Other apps
            if ticks.is_multiple_of(5)
                && ["vmix", "streamlabs"]
                    .iter()
                    .any(|id| settings.connections.contains_key(*id))
                && !checking_apps.swap(true, std::sync::atomic::Ordering::AcqRel)
            {
                // Off the loop, so a slow or missing app never holds up the tick; one
                // check at a time
                let hub = hub.clone();
                let checking = checking_apps.clone();
                tokio::spawn(async move {
                    hub.check_other_apps().await;
                    checking.store(false, std::sync::atomic::Ordering::Release);
                });
            }
            // Now playing keys (plan 6.49): the song, read every 3 s, only while the deck
            // has one. Title and artist only, and they stay on this PC and its phones.
            if ticks.is_multiple_of(3) && (hub.wants_song() || home_wants_song(&settings)) {
                let laptop = self.inner.laptop.clone();
                let song = tokio::task::spawn_blocking(move || laptop.now_playing())
                    .await
                    .ok()
                    .flatten();
                hub.set_song(song.clone());
                if self.snapshot().song != song {
                    self.change_view(|view| {
                        if song.is_some() {
                            view.last_song = song.clone();
                        }
                        view.song = song;
                    });
                }
            }
            // PC slider keys (plan 9.13): Windows' and programs' volumes, read every 2 s,
            // only while the deck has one, so a change made in Windows shows on the key
            if ticks.is_multiple_of(2) && !hub.wants_pc_volumes().is_empty() {
                hub.read_pc_volumes().await;
            }
            if let Some(switch) = switch {
                if hub.use_deck(&switch.deck).ok {
                    self.tell(true, switch.words);
                }
            }
            // Modes (final design): after the decks, so a mode's deck has the last word
            let moment = deck_core::modes::Moment {
                live,
                front: &front,
                weekday,
                minute,
            };
            let change =
                lock(&self.inner.modes).tick(&settings.modes, settings.modes_auto, &moment);
            if let Some(change) = change {
                self.mode_changed(&settings, change);
            }
            // A call while live: the mode stays, and the other one is offered once
            if settings.modes_auto {
                let offer = lock(&self.inner.modes)
                    .offer_while_live(&settings.modes, &moment)
                    .cloned();
                if let Some(other) = offer {
                    self.offer_mode(&settings, &other);
                }
            }
        }
    }

    /// Home's Now playing widget: play or pause what Windows is playing.
    pub fn play_pause(&self) {
        let laptop = self.inner.laptop.clone();
        std::thread::spawn(move || {
            let _ = laptop.media("play_pause");
        });
    }

    /// Settings › Modes, the status bar's mode menu or a phone's banner: a mode picked by
    /// hand (None: no mode). It holds until the next thing that starts a mode.
    pub fn pick_mode(&self, id: Option<&str>) {
        let settings = self.inner.hub.settings();
        let change = lock(&self.inner.modes).pick(&settings.modes, id);
        if let Some(change) = change {
            self.mode_changed(&settings, change);
        }
    }

    /// A call program came to the front while live: the mode on stays, the phones' banner
    /// offers the other one, and the window says so.
    pub(super) fn offer_mode(&self, settings: &Settings, other: &deck_core::modes::Mode) {
        let on = lock(&self.inner.modes)
            .current()
            .and_then(|id| settings.modes.iter().find(|mode| mode.id == id))
            .map(|mode| mode.name.clone())
            .unwrap_or_default();
        let why = format!("You're live, so {on} stays on");
        self.inner.hub.offer_mode(&on, &why, &other.name, &other.id);
        self.tell(
            true,
            format!("You're live, so {on} stays on. Switch to {} from the mode at the top if you want it.", other.name),
        );
    }

    /// A mode came on or went off: the phones' deck, the window's Home and accent, the
    /// phones' banner.
    pub(super) fn mode_changed(&self, settings: &Settings, change: deck_core::modes::Change) {
        let mode = change
            .to
            .as_deref()
            .and_then(|id| settings.modes.iter().find(|mode| mode.id == id));
        let name_of = |id: &Option<String>| {
            id.as_deref()
                .and_then(|id| settings.modes.iter().find(|mode| mode.id == id))
                .map(|mode| mode.name.clone())
                .unwrap_or_default()
        };
        if let Some(mode) = mode {
            if !mode.deck.is_empty()
                && settings.profiles.iter().any(|p| p.name == mode.deck)
                && settings.profile().name != mode.deck
            {
                self.inner.hub.use_deck(&mode.deck);
            }
        }
        let why = change.why.clone();
        self.inner.hub.set_mode(
            &mode.map(|mode| mode.name.clone()).unwrap_or_default(),
            if change.by_hand { "" } else { &why },
            &name_of(&change.from),
            change.from.as_deref().unwrap_or(""),
        );
        let id = change.to.clone();
        self.change_view(|view| {
            view.mode = id;
            view.mode_why = why;
        });
    }
}
