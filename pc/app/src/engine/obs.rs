//! OBS from this PC: finding it, its password, what it says, its figures and its names.

use super::*;

impl Engine {
    /// Scene pictures on keys, only while turned on: one small picture of the scene on
    /// air each time OBS puts a new one on air (never a stream of them). Turned off, the
    /// pictures go and OBS is asked for none.
    pub(super) async fn follow_scene_pictures(self) {
        let mut stop = self.inner.stop.subscribe();
        let mut taken: Option<String> = None;
        loop {
            tokio::select! {
                _ = tokio::time::sleep(self.inner.stats_every.min(Duration::from_secs(1))) => {}
                _ = stop.changed() => return,
            }
            if !self.inner.hub.settings().scene_pictures {
                if taken.take().is_some() || !self.inner.view.borrow().scene_pictures.is_empty() {
                    self.change_view(|view| view.scene_pictures.clear());
                }
                continue;
            }
            let scene = self.inner.view.borrow().state["scene"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            if scene.is_empty() || taken.as_deref() == Some(scene.as_str()) {
                continue;
            }
            let request = json!({
                "sourceName": scene,
                "imageFormat": "ppm",
                "imageWidth": deck_core::ppm::KEY_PICTURE_WIDTH,
            });
            let Ok(reply) = self
                .inner
                .runner
                .call_obs("GetSourceScreenshot", request)
                .await
            else {
                continue; // OBS closed or busy: try on the next scene change
            };
            taken = Some(scene.clone());
            if let Some(picture) =
                deck_core::ppm::from_obs(reply["imageData"].as_str().unwrap_or_default())
            {
                self.change_view(|view| {
                    view.scene_pictures.insert(scene, Arc::new(picture));
                });
            }
        }
    }

    /// Ask OBS for its scene and source names, for the deck editor (OBS's own list:
    /// nothing is guessed). The view has them a moment later.
    pub fn fetch_names(&self) {
        let engine = self.clone();
        self.inner
            .runtime
            .spawn(async move { engine.read_names().await });
    }

    pub(super) async fn read_names(&self) {
        let scenes = self.inner.hub.scenes();
        let runner = &self.inner.runner;
        let answer = runner.call_obs("GetInputList", Value::Null).await;
        let inputs = answer.unwrap_or_default()["inputs"].take();
        let (mut sources, mut kinds) = (Vec::new(), std::collections::BTreeMap::new());
        for input in inputs.as_array().into_iter().flatten() {
            let Some(name) = input["inputName"].as_str() else {
                continue;
            };
            sources.push(name.to_string());
            if let Some(kind) = input["inputKind"].as_str() {
                kinds.insert(name.to_string(), kind.to_string());
            }
        }
        // The filters each has: OBS answers one source at a time, a millisecond or so each
        let mut filters = std::collections::BTreeMap::new();
        for name in sources.iter().chain(&scenes).take(MOST_ASKED_FOR_FILTERS) {
            let asked = json!({"sourceName": name});
            let Ok(answer) = runner.call_obs("GetSourceFilterList", asked).await else {
                continue;
            };
            let names: Vec<String> = answer["filters"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|filter| filter["filterName"].as_str())
                .map(str::to_string)
                .collect();
            if !names.is_empty() {
                filters.insert(name.clone(), names);
            }
        }
        let (vertical, transitions) = self.inner.hub.vertical_scenes_and_transitions();
        self.change_view(|view| {
            view.names = crate::view::ObsNames {
                scenes,
                sources,
                kinds,
                filters,
                vertical,
                transitions,
            }
        });
    }

    /// OBS is here for the first time (the user's own, not the practice one): Panic gets
    /// its first steps, and a deck made before OBS was there gets its scene, mic and sound
    /// keys (beta.10's hand test: both stayed empty after the first setup).
    pub(super) fn set_up_from_obs(&self) {
        let before = self.inner.hub.settings();
        let mut settings = before.clone();
        let scenes = self.inner.hub.scenes();
        let (mic, desktop) = self.inner.hub.sound_names();
        let words =
            crate::setup::first_panic(&mut settings, &scenes, mic.as_deref(), desktop.as_deref());
        crate::templates::fill_from_obs(&mut settings, &scenes, mic, desktop);
        if settings == before || self.save_settings(settings).is_err() {
            return;
        }
        if let Some(words) = words {
            self.log("Panic is set up", words, "ok");
        }
    }

    /// The OBS password typed on the PC, used next time the app knocks. Empty forgets it.
    pub fn set_obs_password(&self, password: &str) -> io::Result<()> {
        let path = self.inner.folder.join(PASSWORD_FILE);
        let password = password.trim();
        if password.is_empty() {
            match std::fs::remove_file(&path) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        } else {
            store::write_whole_file(&path, format!("{password}\n").as_bytes())?;
        }
        self.inner.obs_wake.notify_one();
        Ok(())
    }

    /// Try OBS again now, not in a few seconds.
    pub fn look_for_obs(&self) {
        self.inner.obs_wake.notify_one();
    }

    /// Passwords to try, in order: given when the app started, OBS's own file, typed
    /// on this PC. A stale one never locks OBS out.
    pub(super) fn passwords(
        &self,
        given: Option<String>,
        found: Option<String>,
    ) -> Vec<Option<String>> {
        let typed = |folder: &Path| {
            std::fs::read_to_string(folder.join(PASSWORD_FILE))
                .ok()
                .map(|text| text.trim().to_string())
                .filter(|text| text.len() <= 200 && !text.chars().any(char::is_control))
        };
        let mut all: Vec<String> = Vec::new();
        for password in [given, found, typed(&self.inner.folder)]
            .into_iter()
            .flatten()
        {
            if !password.is_empty() && !all.contains(&password) {
                all.push(password);
            }
        }
        if all.is_empty() {
            vec![None]
        } else {
            all.into_iter().map(Some).collect()
        }
    }

    pub(super) fn events_wanted(&self) -> Events {
        let watching = self.inner.watching_level.load(Ordering::Relaxed)
            || self.inner.testing_mic.load(Ordering::Relaxed);
        if self.inner.hub.settings().mic_guard.on || watching {
            Events::ALL | Events::INPUT_VOLUME_METERS // Mic Guard reads the mic's level
        } else {
            Events::ALL
        }
    }

    /// Mic Guard was turned on or off: OBS's meters come, or stop.
    pub(super) fn listen_to_meters(&self) {
        let Some(obs) = lock(&self.inner.obs).clone() else {
            return;
        };
        let events = self.events_wanted();
        self.inner.runtime.spawn(async move {
            let _ = obs.reidentify(events).await;
        });
    }

    /// The Stats page opened or closed: while it is open, OBS's figures are read every 2
    /// seconds even off air; closed and off air, they aren't read at all.
    pub fn watch_stats(&self, on: bool) {
        let was = self.inner.watching_stats.swap(on, Ordering::Relaxed);
        if !on || was {
            return;
        }
        // The whole PC, every 2 seconds while the page is open: the processor, graphics
        // card, memory and space, the program in front and Windows' mic mute
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let mut round = 0u32;
            while engine.inner.watching_stats.load(Ordering::Relaxed) {
                let laptop = engine.inner.laptop.clone();
                let meter = engine.inner.meter.clone();
                let every_fifth = round.is_multiple_of(5);
                let read = tokio::task::spawn_blocking(move || {
                    let load = meter.lock().ok().map(|mut meter| {
                        meter
                            .get_or_insert_with(deck_system::load::Meter::new)
                            .read()
                    });
                    let open = every_fifth.then(|| laptop.running_apps());
                    (load, laptop.front_app(), open, laptop.mic_muted())
                })
                .await;
                if let Ok((load, front, open, muted)) = read {
                    let wall = chrono::Utc::now().timestamp();
                    engine.change_figures(|view| {
                        if let Some(load) = load {
                            view.loads.push((wall, load.cpu, load.gpu));
                            view.loads.retain(|(at, _, _)| *at >= wall - 10 * 60);
                            view.pc_load = Some(load);
                        }
                        view.front_app = front;
                        if let Some(open) = open {
                            view.open_apps = open;
                        }
                        view.windows_mic_muted = muted;
                    });
                }
                round = round.wrapping_add(1);
                tokio::time::sleep(engine.inner.stats_every).await;
            }
        });
    }

    /// Show the mic's level, ten times a second, while Settings is open at Mic Guard;
    /// stop when it closes. Only a number: nothing is recorded.
    pub fn watch_level(&self, on: bool) {
        let was = self.inner.watching_level.swap(on, Ordering::Relaxed);
        if was == on {
            return;
        }
        self.listen_to_meters();
        if !on {
            self.change_figures(|view| view.mic_level = None);
            return;
        }
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            // Drawn again only when the bar visibly moves (a twentieth) or Hears you
            // changes: the window stays light on an old laptop
            let mut drawn: Option<(i64, bool)> = None;
            while engine.inner.watching_level.load(Ordering::Relaxed) {
                let level = engine.inner.hub.mic_level();
                let threshold = engine.inner.hub.settings().mic_guard.threshold_db;
                let look = level.map(|db| {
                    (
                        (crate::setup::level_share(db) * 20.0).round() as i64,
                        db >= threshold,
                    )
                });
                if look != drawn {
                    drawn = look;
                    engine.change_figures(|view| view.mic_level = level);
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        });
    }

    /// Whether OBS Studio has a window open on this PC (not the stand-in).
    pub(super) async fn obs_is_open(&self) -> bool {
        if matches!(self.inner.choice, ObsChoice::StandIn) {
            return false;
        }
        let laptop = self.inner.laptop.clone();
        tokio::task::spawn_blocking(move || laptop.running_apps())
            .await
            .unwrap_or_default()
            .iter()
            .any(|program| OBS_PROGRAMS.contains(&program.to_lowercase().as_str()))
    }

    /// One try at OBS. The error is what to tell the person.
    pub(super) async fn connect_obs(&self) -> Result<Client, String> {
        let (url, passwords) = match &self.inner.choice {
            ObsChoice::StandIn => {
                let url = self
                    .inner
                    .stand_in
                    .as_ref()
                    .map(FakeObs::url)
                    .unwrap_or_default();
                (url, vec![None])
            }
            ObsChoice::At { url, password } => {
                (url.clone(), self.passwords(password.clone(), None))
            }
            ObsChoice::ThisPc {
                port,
                password,
                settings_file,
            } => {
                let found = find::find_on_this_pc(settings_file.as_slice());
                if let Some(found) = &found {
                    if !found.enabled && port.is_none() {
                        return Err(OBS_REMOTE_OFF.into());
                    }
                }
                let port = port
                    .or(found.as_ref().map(|found| found.port))
                    .unwrap_or(find::DEFAULT_PORT);
                let passwords = self.passwords(password.clone(), found.map(|found| found.password));
                (format!("ws://127.0.0.1:{port}"), passwords)
            }
        };
        let events = self.events_wanted();
        for password in &passwords {
            match Client::connect(&url, password.as_deref(), events).await {
                Ok(client) => return Ok(client),
                Err(ConnectError::NeedsPassword | ConnectError::WrongPassword) => continue,
                Err(ConnectError::NotReachable(_)) => {
                    // OBS open with its remote control off looks like OBS closed from
                    // here: on a new PC that is the usual first problem, so say which
                    if self.obs_is_open().await {
                        return Err(OBS_REMOTE_OFF.into());
                    }
                    return Err("OBS is closed. Open OBS and the deck comes back by itself.".into());
                }
                Err(ConnectError::UnsupportedVersion) => {
                    return Err(
                        "This OBS is too old for the app. Update OBS to version 28 or newer."
                            .into(),
                    )
                }
                Err(ConnectError::Protocol(_)) => {
                    return Err(
                        "OBS answered in a way the app doesn't understand. Update OBS.".into(),
                    )
                }
            }
        }
        Err("OBS asked for a password and none worked. Type OBS's password in the app: OBS shows it in Tools › WebSocket Server Settings.".into())
    }

    pub(super) fn obs_gone(&self, words: &str) {
        self.inner.runner.set_obs(None);
        let was_connected = lock(&self.inner.obs).take().is_some();
        if was_connected && !words.is_empty() {
            self.log(
                "OBS closed",
                "The deck comes back when OBS opens",
                "neutral",
            );
        }
        self.inner.hub.detach(words);
        let practice = self.inner.stand_in.is_some();
        self.change_view(|view| {
            view.obs = ObsView {
                connected: false,
                practice,
                words: words.to_string(),
                version: String::new(),
            }
        });
    }

    pub(super) async fn obs_live(&self, obs: &Client) -> Option<Live> {
        let start = Instant::now();
        Live::start(
            obs,
            self.inner.hub.settings().mic_guard,
            Arc::new(move || start.elapsed().as_secs_f64()),
            Arc::new(|| {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs_f64())
                    .unwrap_or(0.0)
            }),
        )
        .await
        .ok()
    }

    /// Wait before trying OBS again; a nudge (a password typed) cuts it short. False
    /// when the app is stopping.
    pub(super) async fn pause(&self, stop: &mut watch::Receiver<bool>, how_long: Duration) -> bool {
        tokio::select! {
            _ = tokio::time::sleep(how_long) => true,
            _ = self.inner.obs_wake.notified() => true,
            _ = stop.changed() => false,
        }
    }

    /// Find OBS, follow it, and find it again whenever it closes, until the app stops.
    pub(super) async fn follow_obs(self) {
        let mut stop = self.inner.stop.subscribe();
        let mut said = String::new();
        loop {
            if *stop.borrow() {
                return;
            }
            if !self.inner.hub.settings().use_obs {
                // A deck for work only: OBS is never looked for
                if said != "off" {
                    said = "off".into();
                    self.obs_gone("");
                }
                if !self.pause(&mut stop, Duration::from_secs(3600)).await {
                    return;
                }
                continue;
            }
            let client = match self.connect_obs().await {
                Ok(client) => Arc::new(client),
                Err(words) => {
                    if words != said {
                        said = words.clone();
                        self.obs_gone(&words);
                    }
                    if !self.pause(&mut stop, self.inner.retry).await {
                        return;
                    }
                    continue;
                }
            };
            said.clear();
            // Events first, so nothing between the first look and following is missed
            let mut events = client.events();
            let Some(live) = self.obs_live(&client).await else {
                said = "OBS didn't answer. Trying again.".into();
                self.obs_gone(&said);
                client.close().await;
                if !self.pause(&mut stop, self.inner.retry).await {
                    return;
                }
                continue;
            };
            self.inner.runner.set_obs(Some(client.clone()));
            *lock(&self.inner.obs) = Some(client.clone());
            self.inner.hub.attach(live);
            self.inner.runner.stay_quiet().await;
            let practice = self.inner.stand_in.is_some();
            let version = client.obs_version().to_string();
            if practice {
                self.log(
                    "Practice OBS started",
                    "The stand-in, not your real OBS",
                    "neutral",
                );
            } else {
                self.log(format!("Connected to OBS {version}"), "", "ok");
            }
            self.change_view(|view| {
                view.obs = ObsView {
                    connected: true,
                    practice,
                    words: if practice {
                        "Practice: the stand-in OBS, not your real one".into()
                    } else {
                        format!("Connected to OBS {version}")
                    },
                    version,
                }
            });
            if !practice {
                self.set_up_from_obs();
            }
            // Its scenes and sources, for every list that offers them
            self.fetch_names();
            // Into my mic: look for the cable each time OBS opens, as it may be new
            if self.snapshot().settings.sounds_into_mic {
                self.check_cable();
            }
            let words = loop {
                tokio::select! {
                    event = events.recv() => match event {
                        Ok(event) => {
                            self.inner.hub.obs_event(&event);
                            // A scene or source made, named or removed in OBS: the lists follow
                            if matches!(
                                event.kind.as_str(),
                                "SceneListChanged"
                                    | "SceneNameChanged"
                                    | "InputCreated"
                                    | "InputRemoved"
                                    | "InputNameChanged"
                            ) {
                                self.fetch_names();
                            }
                            // A mic added after the app found OBS: used at once, not at the
                            // next start. OBS gives it its place a moment after making it
                            if self.inner.hub.mic_came_or_went(&event) {
                                tokio::time::sleep(Duration::from_millis(400)).await;
                                if let Some(live) = self.obs_live(&client).await {
                                    self.inner.hub.attach(live);
                                }
                            }
                        }
                        Err(RecvError::Lagged(_)) => {
                            // Fell behind OBS: ask it for everything again
                            if let Some(live) = self.obs_live(&client).await {
                                self.inner.hub.attach(live);
                            }
                        }
                        Err(RecvError::Closed) => break "OBS closed. The deck comes back when OBS opens.",
                    },
                    _ = client.closed() => break "OBS closed. The deck comes back when OBS opens.",
                    _ = self.inner.obs_wake.notified() => {
                        if !self.inner.hub.settings().use_obs {
                            break "";
                        }
                    }
                    _ = stop.changed() => {
                        client.close().await;
                        return;
                    }
                }
            };
            client.close().await;
            said = words.to_string();
            self.obs_gone(words);
            if !self.inner.hub.settings().use_obs {
                said = "off".into();
            }
        }
    }

    /// While live, read the stream's sending speed and dropped frames from OBS every
    /// 2 seconds; never while off air.
    pub(super) async fn follow_stream_stats(self) {
        let mut stop = self.inner.stop.subscribe();
        let mut last: Option<(u64, Instant)> = None;
        let mut off_air: u32 = 0;
        // OBS's frames a second as set, read once while it answers (0: not yet)
        let mut fps_set = 0.0;
        // The stream's health judges time from here (owner's pick, 16 Dec)
        let began = Instant::now();
        loop {
            tokio::select! {
                _ = tokio::time::sleep(self.inner.stats_every) => {}
                _ = stop.changed() => return,
            }
            let live = self.inner.view.borrow().state["live"] == true;
            if !live {
                // Off air, every 15th reading: how much space is free where OBS records,
                // for the check before going live
                if off_air.is_multiple_of(15) {
                    let stats = self.inner.runner.call_obs("GetStats", Value::Null).await;
                    let free = stats.ok().and_then(|s| s["availableDiskSpace"].as_f64());
                    self.inner.hub.set_disk_free(free);
                    let check = self.inner.hub.check(false);
                    if self.inner.view.borrow().check != check {
                        self.change_view(|view| view.check = check);
                    }
                }
                if off_air == 0 {
                    self.inner.hub.stream_ended();
                }
                off_air = off_air.wrapping_add(1);
                last = None;
                if self.inner.view.borrow().stream.is_some()
                    || !self.inner.view.borrow().speeds.is_empty()
                {
                    self.change_figures(|view| {
                        view.stream = None;
                        view.speeds.clear();
                    });
                }
                // The Stats page is open: OBS's own figures, off air too
                if self.inner.watching_stats.load(Ordering::Relaxed) {
                    let general = self.inner.runner.call_obs("GetStats", Value::Null).await;
                    fps_set = self.fps_set(fps_set).await;
                    let figures = general.ok().and_then(|g| obs_stats(&g, fps_set));
                    if self.inner.view.borrow().obs_stats != figures {
                        self.change_figures(|view| view.obs_stats = figures);
                    }
                } else if self.inner.view.borrow().obs_stats.is_some() {
                    self.change_figures(|view| view.obs_stats = None);
                }
                continue;
            }
            off_air = 0;
            let Ok(status) = self
                .inner
                .runner
                .call_obs("GetStreamStatus", Value::Null)
                .await
            else {
                continue;
            };
            let bytes = status["outputBytes"].as_u64().unwrap_or(0);
            let skipped = status["outputSkippedFrames"].as_f64().unwrap_or(0.0);
            let total = status["outputTotalFrames"].as_f64().unwrap_or(0.0);
            let now = Instant::now();
            // Dropped frames, a falling speed, nothing sent, reconnecting: the phones warn
            self.inner.hub.stream_status(deck_core::health::Sample {
                at: now.duration_since(began).as_secs_f64(),
                bytes,
                skipped: skipped as u64,
                total: total as u64,
                reconnecting: status["outputReconnecting"].as_bool().unwrap_or(false),
            });
            let kbps = match last {
                Some((before, then)) if bytes >= before => {
                    let seconds = now.duration_since(then).as_secs_f64().max(0.001);
                    ((bytes - before) as f64 * 8.0 / 1000.0 / seconds).round() as u64
                }
                _ => 0,
            };
            let first = last.is_none();
            last = Some((bytes, now));
            if first {
                // A new stream: its own chart, from empty
                self.change_figures(|view| view.speeds.clear());
                continue; // the speed needs two readings
            }
            // OBS's processor share and frames drawn in time, for the rings (plan 6.56)
            let mut general = self
                .inner
                .runner
                .call_obs("GetStats", Value::Null)
                .await
                .unwrap_or_default();
            let lasted = status["outputDuration"].as_u64().unwrap_or(0);
            self.inner.runner.since_live(lasted, &mut general);
            let drawn_total = general["renderTotalFrames"].as_f64().unwrap_or(0.0);
            let drawn_late = general["renderSkippedFrames"].as_f64().unwrap_or(0.0);
            let stats = StreamStats {
                dropped: skipped as u64,
                sent: total as u64,
                cpu: general["cpuUsage"]
                    .as_f64()
                    .unwrap_or(0.0)
                    .clamp(0.0, 100.0),
                drawn_percent: if drawn_total > 0.0 {
                    (100.0 - drawn_late * 100.0 / drawn_total).clamp(0.0, 100.0)
                } else {
                    100.0
                },
                kbps,
                dropped_percent: if total > 0.0 {
                    skipped * 100.0 / total
                } else {
                    0.0
                },
            };
            fps_set = self.fps_set(fps_set).await;
            let figures = obs_stats(&general, fps_set);
            let wall = chrono::Utc::now().timestamp();
            self.change_figures(|view| {
                view.stream = Some(stats);
                view.obs_stats = figures;
                view.speeds.push((wall, kbps));
                let oldest = wall - 30 * 60;
                view.speeds.retain(|(at, _)| *at >= oldest);
            });
        }
    }

    /// OBS's frames a second as set in its Video settings, asked for until it answers.
    pub(super) async fn fps_set(&self, known: f64) -> f64 {
        if known > 0.0 {
            return known;
        }
        let Ok(video) = self
            .inner
            .runner
            .call_obs("GetVideoSettings", Value::Null)
            .await
        else {
            return 0.0;
        };
        let top = video["fpsNumerator"].as_f64().unwrap_or(0.0);
        let bottom = video["fpsDenominator"].as_f64().unwrap_or(1.0).max(1.0);
        top / bottom
    }
}
