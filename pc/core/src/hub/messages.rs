//! What a phone is told: the deck, its keys and pages, the state and the words on them.

use super::*;

pub(super) fn alert_message(alert: &Alert) -> Value {
    match alert {
        Alert::Raised { kind, text } => json!({"type": "alert", "kind": kind, "text": text}),
        Alert::Cleared { kind } => json!({"type": "alert_clear", "kind": kind}),
    }
}

pub(super) fn state_message(state: &State, runner: &Runner) -> Value {
    let body = match &state.live {
        Some(live) => live.state().to_json(),
        None => json!({"obs": "closed", "text": state.obs_problem}),
    };
    let mut message = json!({"type": "state"});
    if let (Value::Object(message), Value::Object(body)) = (&mut message, body) {
        message.extend(body);
    }
    // Another streaming app live counts as live (plan 6.69); its start time isn't known
    if !state.other_live.is_empty() {
        message["otherLive"] = json!(state.other_live);
        message["liveAny"] = json!(true);
    }
    message["canUndo"] = json!(runner.can_undo());
    // A call program open on the PC (final design, "Tablet: Meetings"): its name and
    // when it opened
    if let Some(app) = &state.windows.call {
        message["call"] = json!({"app": app, "since": state.windows.call_since});
    }
    // The next call on the calendar: its title and start; hidden without one
    if let Some((title, at)) = &state.windows.next_call {
        message["nextCall"] = json!({"title": title, "at": at});
    }
    // The mode on now (final design): the status bar's words, and a banner on a change
    if state.mode.4 > 0 {
        let (name, why, before, before_id, serial) = &state.mode;
        message["mode"] = json!({
            "name": name,
            "why": why,
            "before": before,
            "beforeId": before_id,
            "serial": serial,
            "offer": state.mode_offer,
        });
    }
    // Older phones read "second"; newer ones which way each key's next tap goes
    message["second"] = json!(state.turn.keys().collect::<Vec<_>>());
    message["turns"] = json!(state.turn);
    message["profile"] = json!(state.settings.profile().name);
    message["usesObs"] = json!(state.settings.use_obs);
    message["soundTest"] = json!(state.sound_test);
    if paused_left(state).is_some() {
        message["guardPausedUntil"] = json!(state.guard_paused_until);
    }
    // The board's sound, while OBS says it's playing
    if let (Some((id, name)), Some(live)) = (&state.now_playing, &state.live) {
        if live.state().board_playing {
            message["nowPlaying"] = json!({"id": id, "name": name});
        }
    }
    // So the phone can run the live clock on the PC's time
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    message["now"] = json!(now);
    // A newer version (final design, phone's What's new): its number and three changes
    if let Some((version, changes)) = &state.update {
        message["update"] = json!({"version": version, "changes": changes});
    }
    // The giveaway for phones (plan 7.8): the count and the winner, never the names
    if crate::modules::shows(&state.settings, "giveaway") {
        if let Some(giveaway) = &state.giveaway {
            let never = never_pick(&state.settings);
            message["giveaway"] =
                giveaway.phone_json(&never, &state.settings.giveaway_mode, now as i64);
        }
    }
    show_words(state, &mut message);
    message
}

/// The show's clocks: the plan's part ("planRun", with ms since it began, so a phone
/// counts on its own clock), a break, and what each plan or break key says ("keyWords").
pub(super) fn show_words(state: &State, message: &mut Value) {
    let now = Instant::now();
    let show = &state.show;
    if let Some(run) = &show.run {
        message["planRun"] = json!({
            "index": run.index,
            "for": now.saturating_duration_since(run.since).as_millis() as u64,
        });
    }
    if let Some(brb) = &show.brb {
        message["breakFrom"] = json!(brb.back_to);
        message["breakLeft"] = json!(brb.until.saturating_duration_since(now).as_millis() as u64);
    }
    let mut words = Map::new();
    let profile = state.settings.profile();
    for key in all_keys(profile) {
        let [step] = key.steps() else { continue };
        // Its app isn't open: the key says so and is dimmed, never pressed into nothing
        if let Some(app) = app_closed(&step.id, &state.windows.running) {
            words.insert(
                key.id.clone(),
                json!({"text": format!("Open {app}"), "tone": "off"}),
            );
            continue;
        }
        // Its app isn't set up yet: said before anyone presses it
        if let Some(app) = needs_setting_up(&step.id, &state.settings) {
            words.insert(key.id.clone(), json!({"text": app, "tone": ""}));
            continue;
        }
        let live = state.live.as_ref().map(|live| live.state());
        let said = match step.id.as_str() {
            "clock.now" => Some((crate::times::of(&chrono::Local::now()), "")),
            "value.random" => state
                .words
                .get(&crate::runner::random_name(step))
                .map(|picked| (picked.clone(), "on")),
            "replay.toggle" => live.map(|live| match live.replay {
                Some(true) => ("On".to_string(), "on"),
                Some(false) => ("Off".to_string(), ""),
                None => ("Set it up in OBS".to_string(), ""),
            }),
            "scene.back" => live
                .filter(|live| !live.scene_before.is_empty())
                .map(|live| (live.scene_before.clone(), "")),
            "transition.set" => live
                .filter(|live| step.field("name") == Some(live.transition.as_str()))
                .map(|_| ("In use".to_string(), "on")),
            "deck.open" => (step.field("name") == Some(profile.name.as_str()))
                .then(|| ("On now".to_string(), "on")),
            "board.play" => state
                .now_playing
                .as_ref()
                .filter(|(_, name)| {
                    step.field("sound") == Some(name.as_str())
                        && live.is_some_and(|live| live.board_playing)
                })
                .map(|_| ("Playing".to_string(), "on")),
            "plan.next" => Some(crate::plan::plan_key_words(
                &state.settings.plan,
                show.run.as_ref(),
                now,
            )),
            "break.timer" => show
                .brb
                .as_ref()
                .map(|brb| crate::plan::break_key_words(brb, now)),
            kind if crate::plan::CLOCK_KEYS.contains(&kind) => {
                let minutes = step
                    .field("minutes")
                    .and_then(|m| m.parse().ok())
                    .unwrap_or(5);
                let clock = show.clocks.get(&key.id).cloned().unwrap_or_default();
                let (text, tone) = clock.words(kind, minutes, now);
                // A running countdown also sends how much is left, for its bar
                match clock
                    .share_left(minutes, now)
                    .filter(|_| kind == "countdown")
                {
                    Some(share) => {
                        words.insert(
                            key.id.clone(),
                            json!({"text": text, "tone": tone, "timeLeft": share}),
                        );
                        None
                    }
                    None => Some((text, tone)),
                }
            }
            NOW_PLAYING => Some(song_words(state.song.as_ref())),
            // A program, file or folder that's gone: Not found, never a silent key
            "app" | "file" | "folder" if path_gone(step.field("path").unwrap_or_default()) => {
                Some(("Not found".to_string(), "off"))
            }
            "words.show" => {
                let name = step.field("name").unwrap_or_default().trim().to_lowercase();
                Some(match state.words.get(&name) {
                    Some(text) => (text.clone(), "on"),
                    None => ("Not set yet".to_string(), ""),
                })
            }
            kind if LIGHT_BARS.contains(&kind) => {
                let (app, room, warmth) = light_bar(key).unwrap_or(("", String::new(), false));
                match light_for(&state.lights, app, &room) {
                    Some(light) => {
                        let level = if warmth {
                            light.warmth
                        } else {
                            Some(light.level)
                        };
                        match level {
                            Some(level) => {
                                let text = if !light.on {
                                    "Off".to_string()
                                } else if warmth {
                                    match level {
                                        0..=33 => "Warm",
                                        34..=66 => "Neutral",
                                        _ => "Cool",
                                    }
                                    .to_string()
                                } else {
                                    format!("{level}%")
                                };
                                words.insert(
                                    key.id.clone(),
                                    json!({"text": text, "tone": if light.on { "" } else { "over" }, "level": level, "muted": !light.on}),
                                );
                                None
                            }
                            // A light without white tones: a dash, as the design says
                            None => Some(("—".to_string(), "")),
                        }
                    }
                    // No light of that app at all: it isn't set up yet (final design's
                    // Everyday deck: "the Lamp bar becomes Set up a light")
                    None if !state.settings.connections.contains_key(app) => {
                        Some(("Set up a light".to_string(), ""))
                    }
                    None => Some(("No answer".to_string(), "")),
                }
            }
            // Nothing to read: a dash in the middle of the bar
            STEPS_BAR => {
                words.insert(
                    key.id.clone(),
                    json!({"text": "—", "tone": "", "level": STEPS_REST, "muted": false}),
                );
                None
            }
            TRANSITION_BAR => {
                match state.live.as_ref().map(|live| live.state().transition_ms) {
                    Some(Some(ms)) => {
                        words.insert(
                            key.id.clone(),
                            json!({"text": transition_words(ms), "tone": "", "level": transition_level(ms), "muted": false}),
                        );
                        None
                    }
                    // Cut, and any transition OBS gives no length
                    Some(None) => Some(("No length".to_string(), "")),
                    None => Some(("OBS is closed".to_string(), "")),
                }
            }
            PC_SLIDER | APP_SLIDER => {
                match pc_slider(key).and_then(|program| state.pc_volumes.get(&program)) {
                    Some(&(volume, muted)) => {
                        let (text, tone) = if muted {
                            ("Muted".to_string(), "over")
                        } else {
                            (format!("{volume}%"), "")
                        };
                        words.insert(
                            key.id.clone(),
                            json!({"text": text, "tone": tone, "level": volume, "muted": muted}),
                        );
                        None
                    }
                    None => Some(("Not playing".to_string(), "")),
                }
            }
            SLIDER => {
                let found = state.live.as_ref().and_then(|live| {
                    let name = step.field("source")?;
                    let volume = live.state().volumes.get(name).copied()?;
                    Some((volume, live.state().muted_sources.contains(name)))
                });
                if let Some((volume, muted)) = found {
                    let (text, tone) = if muted {
                        ("Muted".to_string(), "over")
                    } else {
                        (format!("{volume}%"), "")
                    };
                    words.insert(
                        key.id.clone(),
                        json!({"text": text, "tone": tone, "level": volume, "muted": muted}),
                    );
                    None
                } else if state.live.is_some() {
                    // OBS is open but hasn't this sound (final design): a dash, never a guess
                    Some(("—".to_string(), ""))
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some((text, tone)) = said {
            words.insert(key.id.clone(), json!({"text": text, "tone": tone}));
        }
    }
    if !words.is_empty() {
        message["keyWords"] = Value::Object(words);
    }
}

/// "Set up vMix" for a key of an app that isn't set up in Settings › Other apps; None once
/// it is, for a light's bar (it says so itself), and for every other key.
pub(super) fn needs_setting_up(id: &str, settings: &Settings) -> Option<String> {
    if LIGHT_BARS.contains(&id) {
        return None;
    }
    let app = deck_apps::app(action_type(id)?.pack)?;
    if settings.connections.contains_key(app.id) {
        return None;
    }
    Some(match app.id {
        "elgato" | "hue" => "Set up a light".to_string(),
        "streamlabs" => "Set up Streamlabs".to_string(),
        _ => format!("Set up {}", app.name),
    })
}

/// The website's three changes for the newest version: words only, each cut to 140
/// characters, at most three; anything else is left out.
pub fn update_changes(data: &Value) -> Vec<String> {
    data.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|line| line.trim().chars().take(140).collect::<String>())
        .filter(|line| !line.is_empty())
        .take(3)
        .collect()
}

/// What a Now playing key says: the song and its artist, or that nothing plays.
pub fn song_words(song: Option<&(String, String)>) -> (String, &'static str) {
    match song {
        Some((title, artist)) if artist.is_empty() => (title.clone(), "on"),
        Some((title, artist)) => (format!("{title} · {artist}"), "on"),
        None => ("Nothing playing".into(), ""),
    }
}

pub(super) fn paused_left(state: &State) -> Option<u64> {
    state
        .guard_paused_until
        .and_then(|until| until.checked_sub(unix_now()))
        .filter(|left| *left > 0)
}

/// The built-in action behind each of the phone's quick buttons (tiles and the live
/// notification). Only these: a phone can never name an action of its own.
/// One part of Panic, picked on the phone when Panic asks first: `mic` (its mute of the
/// mic OBS uses), `camera` (the sources it hides), `scene` (its safe scene) or `sound`
/// (every mute). None: all of it. Only Panic's own steps, never a new one.
pub fn panic_only(
    steps: &[Action],
    only: Option<&str>,
    mic: Option<&str>,
) -> Result<Vec<Action>, &'static str> {
    let keep = |step: &Action| match only {
        None => true,
        Some("mic") => step.id == "mute" && mic.is_some() && step.field("source") == mic,
        Some("camera") => step.id == "hide",
        Some("scene") => step.id == "scene",
        Some("sound") => step.id == "mute",
        Some(_) => false,
    };
    let picked: Vec<Action> = steps.iter().filter(|step| keep(step)).cloned().collect();
    match (only, picked.is_empty()) {
        (Some("mic" | "camera" | "scene" | "sound"), true) => {
            Err("Panic doesn't do that yet. Add it in Settings › Panic on the PC.")
        }
        (Some("mic" | "camera" | "scene" | "sound") | None, _) => Ok(picked),
        _ => Err("The PC app doesn't know that part of Panic. Update it."),
    }
}

pub fn quick_action(what: &str) -> Option<&'static str> {
    match what {
        "clip" => Some("replay.save"),
        "mute_everywhere" => Some("mic.all.toggle"),
        // The Mark tile and the notification's Mark: this moment, for After the stream
        "mark" => Some("chapter.add"),
        // Panic's sheet: held until its bar fills, never a tap
        "end_stream" => Some("stream.stop"),
        _ => None,
    }
}

/// What a phone opens on: `{"type": "job", "job": "deck"}`, or chat, a tally light for a
/// scene, or a desk sign. A phone no longer listed (removed) goes back to its keys.
pub(super) fn job_message(job: Option<&crate::deck::PhoneJob>) -> Value {
    let mut message = job.map_or_else(|| json!({"job": "deck"}), |job| job.to_json());
    message["type"] = json!("job");
    message
}

pub(super) fn deck_message(state: &State) -> Value {
    let settings = &state.settings;
    let profile = settings.profile();
    let mut pages: Vec<Value> = profile
        .pages
        .iter()
        .map(|page| json!({"id": page.id, "name": page.name, "icon": page.icon, "keys": page_keys(&page.keys)}))
        .collect();
    for page in &mut pages {
        mark_modules_off(page, profile, settings);
    }
    // The bar (plan 6.61): links go as the whole key they point at, with its own id, so
    // its state words match. A page with pins of its own carries them; phones use
    // `page.bar` and else the deck's
    let bar_info = |keys: Vec<Key>| {
        let mut bar = json!({"keys": keys.iter().map(key_info).collect::<Vec<_>>()});
        mark_modules_off(&mut bar, profile, settings);
        bar["keys"].take()
    };
    if profile.bar_per_page {
        for (page, info) in profile.pages.iter().zip(&mut pages) {
            if let Some(own) = &page.bar {
                info["bar"] = bar_info(profile.resolve(own));
            }
        }
    }
    let bar = json!({"keys": bar_info(profile.resolve(&profile.bar))});
    let bar_keys: Vec<Key> = profile
        .resolve(&profile.bar)
        .into_iter()
        .chain(profile.own_bar_keys().into_iter().cloned())
        .collect();
    let vertical = settings
        .profile()
        .pages
        .iter()
        .flat_map(|p| &p.keys)
        .chain(&bar_keys)
        .any(|key| {
            let mut all = vec![key];
            if let Body::Folder(pages) = &key.body {
                all.extend(pages.iter().flat_map(|p| &p.keys));
            }
            all.iter()
                .flat_map(|k| k.steps())
                .any(|step| step.id.starts_with("vertical."))
        });
    json!({
        "type": "deck",
        "id": state.deck_id,
        "app": crate::APP_NAME,
        "profile": profile.name,
        "profiles": settings.profiles.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
        "profileIcons": settings.profiles.iter().map(|p| p.icon.as_str()).collect::<Vec<_>>(),
        "pages": pages,
        "bar": bar["keys"],
        "plan": settings.plan.iter().map(crate::plan::Part::to_json).collect::<Vec<_>>(),
        "showBar": profile.show_bar,
        "tabs": {"order": profile.tab_order, "hide": hidden_tabs(settings)},
        // The watch's own order (final design, "Edit keys for every device"); empty
        // follows the phone's
        "watchOrder": profile.watch_order,
        "tabletOrder": profile.tablet_order,
        // Modules switched off (plan 6.35): the phone hides their tabs, tools and jobs
        "modulesOff": settings.modules_off,
        // Page switches off inside modules that are on (plan 6.108): Show plan off hides
        // the phone's Plan tool. An older phone ignores this and keeps today's tools.
        "switchesOff": crate::modules::switches_off(settings),
        // The picture by its id only: the phone gets its pixels as a key picture
        "me": {"name": settings.me_name, "color": settings.me_color, "picture": settings.me_picture},
        // With OBS in use Panic is always there, as on the PC: with no steps it says so
        "panic": settings.use_obs || !settings.panic.is_empty(),
        "panicAskFirst": settings.panic_ask_first,
        "usesObs": settings.use_obs,
        // Channel names only: the phone reads public chat itself, never through the PC
        // Chat switched off (plan 6.108): no channels, so the phone stops reading chat, the
        // older phone apps too
        "chat": if crate::modules::shows(settings, "chat") {
            json!({"twitch": settings.chat_twitch, "youtube": settings.chat_youtube, "kick": settings.chat_kick})
        } else {
            json!({})
        },
        // The PC shows chat on top of games (plan 7.4): the phone passes its new lines on
        // A giveaway open needs chat's lines too (plan 7.8)
        "chatOnPc": (settings.chat_overlay != "off" && crate::modules::shows(settings, "overlay"))
            || (crate::modules::shows(settings, "chat") && giveaway_open(state)),
        // Any key for the vertical canvas: then the phone shows the vertical stream too
        "vertical": vertical,
        // Settings › Look on phones too: the accent and link, after the contrast guard
        "look": phone_look(settings),
    })
}

/// Whether a giveaway is open now (plan 7.8).
pub(super) fn giveaway_open(state: &State) -> bool {
    crate::modules::shows(&state.settings, "giveaway")
        && state.giveaway.as_ref().is_some_and(|g| g.open())
}

/// Why a giveaway can't run now, or None: its switch, or Chat's, is off.
pub(super) fn giveaway_off(settings: &Settings) -> Option<&'static str> {
    if !crate::modules::shows(settings, "giveaway") {
        Some("Giveaway is off: turn it on in Settings › Modules")
    } else if !crate::modules::shows(settings, "chat") {
        Some("Giveaways take entries from chat: turn Chat on in Settings › Modules")
    } else {
        None
    }
}

/// The sites a new giveaway takes entries from: those picked, else every site with a
/// channel.
pub fn giveaway_platforms(settings: &Settings) -> Vec<String> {
    if !settings.giveaway_platforms.is_empty() {
        return settings.giveaway_platforms.clone();
    }
    [
        ("twitch", &settings.chat_twitch),
        ("youtube", &settings.chat_youtube),
        ("kick", &settings.chat_kick),
    ]
    .into_iter()
    .filter(|(_, channel)| !channel.trim().is_empty())
    .map(|(site, _)| site.to_string())
    .collect()
}

/// The Never pick list as it stands: changed by hand, or your channels and common bots.
pub fn never_pick(settings: &Settings) -> Vec<String> {
    settings
        .giveaway_never
        .clone()
        .unwrap_or_else(|| crate::giveaway::first_never(settings))
}

/// A chat site's name as people say it.
pub fn site_name(platform: &str) -> &'static str {
    match platform {
        "youtube" => "YouTube",
        "kick" => "Kick",
        _ => "Twitch",
    }
}

/// The deck's hidden tabs, and those of modules switched off (plan 6.35).
pub(super) fn hidden_tabs(settings: &Settings) -> Vec<String> {
    let mut hide = settings.profile().hide_tabs.clone();
    for tab in ["sounds", "chat"] {
        if !crate::modules::shows_tab(settings, tab) && !hide.iter().any(|h| h == tab) {
            hide.push(tab.to_string());
        }
    }
    hide
}

/// Marks each key of a page (and its folders' pages) whose module is off with that
/// module's name (plan 6.35): the phone shows "Module off" and doesn't send the tap.
pub(super) fn mark_modules_off(
    page: &mut Value,
    profile: &crate::deck::Profile,
    settings: &Settings,
) {
    let Some(keys) = page.get_mut("keys").and_then(Value::as_array_mut) else {
        return;
    };
    for info in keys {
        if let Some(pages) = info.get_mut("pages").and_then(Value::as_array_mut) {
            for inner in pages {
                mark_modules_off(inner, profile, settings);
            }
        }
        let id = info["id"].as_str().unwrap_or_default().to_string();
        if let Some(off) =
            find_key(profile, &id).and_then(|key| crate::modules::key_off(key, settings))
        {
            info["moduleOff"] = json!(off);
            // What the key says (plan 6.108); an older phone says "Module off" for both
            info["offSays"] = json!(crate::modules::key_off_words(off));
        }
    }
}

/// The pictures the deck in use shows on its keys (folders, the bar, second taps too).
pub(super) fn pictures_shown(settings: &Settings) -> BTreeSet<String> {
    fn add(key: &Key, ids: &mut BTreeSet<String>) {
        if let Some(id) = crate::pictures::id_of(&key.icon) {
            ids.insert(id.to_string());
        }
        for turn in &key.turns {
            add(turn, ids);
        }
        if let Body::Folder(pages) = &key.body {
            for key in pages.iter().flat_map(|page| &page.keys) {
                add(key, ids);
            }
        }
    }
    let profile = settings.profile();
    let mut ids = BTreeSet::new();
    let own = profile.own_bar_keys();
    for key in profile.pages.iter().flat_map(|p| &p.keys).chain(own) {
        add(key, &mut ids);
    }
    // The person's own picture (plan 5.3) travels the same way
    if let Some(id) = crate::pictures::id_of(&settings.me_picture) {
        ids.insert(id.to_string());
    }
    ids
}

/// The key with this id on a deck: its pages, its folders' pages, its bottom bar. A
/// linked pin has its key's id, so it finds the key itself.
pub(super) fn find_key<'a>(profile: &'a crate::deck::Profile, id: &str) -> Option<&'a Key> {
    all_keys(profile).into_iter().find(|key| key.id == id)
}

/// How busy the PC is, in whole percent, each only when Windows says it.
pub(super) fn add_load(numbers: &mut Value, load: crate::laptop::PcLoad) {
    for (name, figure) in [
        ("pcProcessor", load.processor),
        ("pcGraphics", load.graphics),
        ("pcMemory", load.memory),
    ] {
        if let Some(percent) = figure.filter(|figure| figure.is_finite()) {
            numbers[name] = json!(percent.clamp(0.0, 100.0).round() as u64);
        }
    }
}

/// Every key of a deck: its pages, its folders' pages and its bar.
pub(super) fn all_keys(profile: &crate::deck::Profile) -> Vec<&Key> {
    let mut keys: Vec<&Key> = Vec::new();
    for page in &profile.pages {
        for key in &page.keys {
            keys.push(key);
            if let Body::Folder(pages) = &key.body {
                keys.extend(pages.iter().flat_map(|page| &page.keys));
            }
        }
    }
    keys.extend(
        profile
            .bar
            .iter()
            .chain(
                profile
                    .pages
                    .iter()
                    .flat_map(|page| page.bar.iter().flatten()),
            )
            .filter_map(|pin| match pin {
                crate::deck::Pin::Key(key) => Some(key),
                crate::deck::Pin::Link(_) => None,
            }),
    );
    keys
}

/// What the phone needs to draw a key: never what it runs.
/// A page's keys for the phones. Two keys with the same icon on one page (Teams mute and
/// Zoom mute) both keep their names: an icon alone would make them look the same.
pub(super) fn page_keys(keys: &[Key]) -> Vec<Value> {
    let mut infos: Vec<Value> = keys.iter().map(key_info).collect();
    let icons: Vec<Value> = infos.iter().map(|info| info["icon"].clone()).collect();
    for info in infos.iter_mut() {
        let twins = icons.iter().filter(|icon| **icon == info["icon"]).count();
        if twins > 1 {
            if let Value::Object(info) = info {
                info.remove("iconOnly");
            }
        }
    }
    infos
}

pub(super) fn key_info(key: &Key) -> Value {
    let mut info = key_kind(key);
    // A private snippet (final design, Work deck): its name stays on the PC
    if matches!(key.steps(), [step] if step.id == "text" && step.field("private").is_some_and(|on| !on.is_empty()))
    {
        info["label"] = json!("Private snippet");
        info["icon"] = json!("lock");
    }
    if !key.color.is_empty() {
        info["color"] = json!(key.color);
    }
    if let Some(second) = key.turns.first() {
        // Taking turns: the phone shows what the next tap does, each way's name and icon
        let other = key_kind(second);
        info["second"] = json!({"label": other["label"], "icon": other["icon"]});
        let ways: Vec<Value> = std::iter::once(key)
            .chain(&key.turns)
            .map(|job| {
                let kind = key_kind(job);
                json!({"label": kind["label"], "icon": kind["icon"]})
            })
            .collect();
        info["ways"] = json!(ways);
        let needs_obs = key
            .turns
            .iter()
            .any(|job| key_kind(job)["needsObs"] == true);
        // Its name says which way the next tap goes
        if let Value::Object(info) = &mut info {
            info.remove("iconOnly");
        }
        info["needsObs"] = json!(info["needsObs"] == true || needs_obs);
    }
    // The other jobs: that they're there, and their names, never what they run
    let mut slots = Map::new();
    for name in [LONG_PRESS, DOUBLE_TAP, SHIFT] {
        if let Some(job) = key.slot(name) {
            let other = key_kind(job);
            slots.insert(
                name.into(),
                json!({"label": other["label"], "icon": other["icon"]}),
            );
            info["needsObs"] = json!(info["needsObs"] == true || other["needsObs"] == true);
        }
    }
    if key.long_press.is_none() {
        if let [step] = key.steps() {
            if crate::plan::CLOCK_KEYS.contains(&step.id.as_str()) && step.id != "countdown" {
                slots.insert(LONG_PRESS.into(), json!({"label": "Reset", "icon": "undo"}));
            }
        }
    }
    if !slots.is_empty() {
        info["slots"] = Value::Object(slots);
    }
    // Where it doesn't show (the key menu's Show on): the phone leaves its place empty
    if key.hidden != 0 {
        info["hideOn"] = json!(key.hidden_on());
    }
    if key.on_watch {
        info["onWatch"] = json!(true);
    }
    if let Some(feel) = bar_feel(key) {
        info["bar"] = feel;
    }
    info
}

/// How a bar key feels on the phones (final design, "Edit deck: a bar key"), from the
/// options set in Edit deck; None for any other key, or a bar with none set.
pub fn bar_feel(key: &Key) -> Option<Value> {
    let [step] = key.steps() else { return None };
    if !is_bar(&step.id) {
        return None;
    }
    let mut feel = Map::new();
    let number = |name: &str| {
        step.field(name)
            .and_then(|text| text.trim().parse::<u8>().ok())
    };
    if let Some(size) = number("barStep") {
        feel.insert("step".into(), json!(size));
    }
    if let Some(travel) = step.field("travel") {
        feel.insert("travel".into(), json!(travel.to_lowercase()));
    }
    if let Some(level) = number("saved").filter(|level| *level <= 100) {
        feel.insert("saved".into(), json!(level));
    }
    if step.field("letGo") == Some("on") {
        feel.insert("letGo".into(), json!(true));
    }
    if let Some(tall) = number("tall").filter(|tall| (2..=3).contains(tall)) {
        feel.insert("tall".into(), json!(tall));
    }
    if step.field("tap") == Some("Mute or unmute") {
        feel.insert("tap".into(), json!("mute"));
    }
    (!feel.is_empty()).then_some(Value::Object(feel))
}

/// A bar key's step on the PC's deck and the mini deck's wheel: its Steps option, or 5.
pub fn bar_step(key: &Key) -> u8 {
    bar_feel(key)
        .and_then(|feel| feel["step"].as_u64())
        .map_or(5, |step| step as u8)
}

pub(super) fn key_kind(key: &Key) -> Value {
    match &key.body {
        Body::Folder(pages) => {
            let pages: Vec<Value> = pages
                .iter()
                .map(
                    |page| json!({"id": page.id, "name": page.name, "icon": page.icon, "keys": page_keys(&page.keys)}),
                )
                .collect();
            json!({
                "id": key.id,
                "label": key.label,
                "icon": if key.icon.is_empty() { "folder" } else { key.icon.as_str() },
                "kind": "group",
                "needsObs": false,
                "hold": false,
                "pages": pages,
            })
        }
        Body::Steps(steps) if steps.len() > 1 => {
            let doing: Vec<&Action> = steps.iter().filter(|step| step.id != "wait").collect();
            json!({
                "id": key.id,
                "label": key.label,
                "icon": if key.icon.is_empty() { "steps" } else { key.icon.as_str() },
                "kind": "steps",
                "needsObs": doing.iter().any(|step| needs_obs(step)),
                "hold": doing.iter().any(|step| hold(step)), // ends a stream: must be held
                "steps": steps.len(), // waits count: the phone says "Step 2 of 4"
            })
        }
        Body::Steps(steps) => {
            let Some(action) = steps.first() else {
                return json!({"id": key.id, "label": key.label, "icon": key.icon, "kind": "none", "needsObs": false, "hold": false});
            };
            let icon = if key.icon.is_empty() {
                crate::actions::icon_of(action)
            } else {
                key.icon.as_str()
            };
            let mut info = json!({
                "id": key.id,
                "label": key.label,
                "icon": icon,
                "kind": action.id,
                "needsObs": needs_obs(action),
                "hold": hold(action),
            });
            if let (Value::Object(info), Value::Object(target)) = (&mut info, target(action)) {
                info.extend(target);
            }
            // Every key shows its name (beta.10's hand test: Save a clip, Go live, End stream
            // and Mark were pictures nobody new could read). One exception:
            // An app key with its program's own icon shows the app's logo alone (plan 7.2);
            // the name stays for screen readers, and Show words brings it back
            if action.id == "app" && crate::pictures::id_of(&key.icon).is_some() {
                info["iconOnly"] = json!(true);
            }
            info
        }
    }
}

pub(super) fn needs_obs(action: &Action) -> bool {
    action_type(&action.id).is_some_and(|kind| kind.needs_obs)
}

pub(super) fn hold(action: &Action) -> bool {
    action_type(&action.id).is_some_and(|kind| kind.hold)
}

/// What a key's light follows on the phone: its scene, or its source.
pub(super) fn target(action: &Action) -> Value {
    let field = |name: &str| action.field(name).unwrap_or_default();
    match action.id.as_str() {
        "scene" => json!({"scene": field("name")}),
        "vertical.scene" => json!({"vscene": field("name")}),
        "mute" | "unmute" | "mute.toggle" | PUSH_TO_TALK => json!({"source": field("source")}),
        _ => Value::Object(Map::new()),
    }
}

/// The PC's accent, link and contrast for the phones, as "#RRGGBB"; null when the person
/// keeps the phones on Midnight's own colours.
pub(super) fn phone_look(settings: &Settings) -> Value {
    if !settings.look_on_phones {
        return Value::Null;
    }
    let (accent, _) =
        crate::looks::accent_for(&settings.accent, settings.accent_hue, settings.accent_light);
    let chosen = crate::looks::look(&settings.look);
    // Mono draws every key as a white outline, on the phone too
    let key_style = if chosen.id == "mono" {
        "outline"
    } else {
        settings.key_style.as_str()
    };
    let mut look = json!({
        // Which look (final design): a phone following the PC shows it, light or dark as
        // that phone's own Light or dark says; a phone that picked its own keeps that
        "id": chosen.id,
        "accent": format!("#{:06X}", accent.accent),
        "link": format!("#{:06X}", accent.link),
        "contrast": settings.contrast,
        "keyStyle": key_style,
        // Look and feel (final design): the keys' corners and the room between them
        "keyShape": settings.key_shape,
        "spacing": settings.key_spacing,
        "glow": settings.glow,
        // Festive touches (plan 4.34): the PC's switch; each phone checks the dates itself
        "festive": settings.festive,
    });
    // A dark look's surfaces and words go to the phone too, Midnight's included (the phone's
    // own look is Midnight too). A light look's are the phone's own (Daylight, Studio): only
    // its id goes, so a phone from before the light looks stays dark.
    if !chosen.day {
        let hex = |c: crate::looks::Rgb| format!("#{c:06X}");
        look["surfaces"] = json!({
            "bg": hex(chosen.bg),
            "surface1": hex(chosen.surface_1),
            "surface2": hex(chosen.surface_2),
            "surface3": hex(chosen.surface_3),
            "line2": hex(chosen.line_2),
            "text": hex(chosen.text),
            "text2": hex(chosen.text_2),
            "text3": hex(chosen.text_3),
        });
    }
    look
}

/// Whether a key can be tried from the key panel before Save: it has steps, isn't a
/// folder, and none of its steps needs the saved deck (push to talk, a desk sign, a
/// routine, a counter or clock, the show plan or a break).
pub fn can_try_unsaved(key: &Key) -> bool {
    !key.is_folder()
        && !key.steps().is_empty()
        && key.steps().iter().all(|step| {
            !step.runs_routine()
                && !crate::plan::CLOCK_KEYS.contains(&step.id.as_str())
                && ![
                    PUSH_TO_TALK,
                    HOLD_KEYS,
                    "clock.now",
                    "sign.set",
                    "number.clips",
                    "plan.next",
                    "break.timer",
                ]
                .contains(&step.id.as_str())
        })
}

/// Two start times for the same stream: OBS's own start time can move by a second
/// between looks.
pub(super) fn near(a: i64, b: i64) -> bool {
    (a - b).abs() <= 5
}

/// One look at OBS during a show: the horizontal stream's scene while it is live, the
/// vertical one's while that is, and when either stopped.
pub(super) fn follow_streams(
    recap: &mut Recap,
    now: i64,
    own_since: Option<i64>,
    scene: &str,
    vertical: Option<&(i64, String)>,
) {
    match own_since {
        Some(since) => {
            recap.main_live(since);
            recap.scene(now, scene);
        }
        None => recap.main_stopped(now),
    }
    match vertical {
        Some((at, name)) => {
            recap.vertical_scene(now, *at, name);
        }
        None => recap.vertical_stopped(now),
    }
}

/// End a show at `at`, or at the last moment it kept when nobody saw it end.
pub(super) fn close(mut recap: Recap, at: Option<i64>) -> Recap {
    let end = at.unwrap_or_else(|| recap.last_seen()).max(recap.started);
    recap.main_stopped(end);
    recap.vertical_stopped(end);
    recap.ended = Some(end);
    recap
}
