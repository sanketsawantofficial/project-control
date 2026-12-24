//! Settings: the page's words, and its buttons wired to the engine.

use super::*;

/// First setup's cards, three to a row, in the order they stand (and so in Tab's order).
const SETUP_USES: [&str; 6] = [
    "streaming",
    "sounds",
    "gaming",
    "work",
    "editing",
    "everyday",
];

/// Settings drawn again from the last view, after a change to files or backups.
pub(super) fn redraw_settings(window: &AppWindow) {
    let model = LATEST.with(|latest| settings_model(&latest.borrow()));
    window.set_settings(in_place(window, model));
}

/// The new values in the lists already on screen: a new list would make every tile, switch
/// and box again, and the keyboard's place on it (or a name half typed) would be gone.
pub(super) fn in_place(window: &AppWindow, mut next: SettingsModel) -> SettingsModel {
    let now = window.get_settings();
    // A module's own switches first: with the same list inside, its row counts as unchanged
    let modules = (next.modules.iter().enumerate())
        .map(|(at, mut card)| {
            if let Some(shown) = now.modules.row_data(at).filter(|shown| shown.id == card.id) {
                card.finer = refresh(shown.finer, card.finer.iter().collect());
            }
            card
        })
        .collect();
    next.modules = refresh(now.modules.clone(), modules);
    // A mode's row holds a name being typed: kept while the modes stay in their places
    if now
        .modes
        .iter()
        .map(|mode| mode.id)
        .eq(next.modes.iter().map(|mode| mode.id))
    {
        same_lists!(now, next: modes);
    }
    // Not the plan: its parts have no names of their own to tell them apart
    same_lists!(now, next:
        mode_decks, mode_accents, uses, scenes, looks, accents, own_colours, own_grid,
        look_cards, accent_dots, ready_pictures, hotkeys, app_checks, app_answers, mini_pages,
        offers, done, report_rows, other_steps, panic_kinds, panic_kind_needs, sources,
        silent_choices, talk_choices, incoming, incoming_check, backups, plan_scenes,
    );
    next
}

pub(super) fn read_backups(engine: &Engine) {
    let list = engine.backups();
    BACKUPS.with(|backups| *backups.borrow_mut() = list);
}

pub(super) fn sound_sources(view: &View) -> (String, String) {
    let mic = view.state["micName"]
        .as_str()
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| view.settings.mic_guard.source.clone());
    let desktop = view.state["levels"]
        .as_array()
        .and_then(|levels| levels.iter().find(|level| level["which"] == "desktop"))
        .and_then(|level| level["name"].as_str())
        .unwrap_or_default()
        .to_string();
    (mic, desktop)
}

pub(super) fn hidden(settings: &deck_core::deck::Settings, module: &str) -> bool {
    settings.hidden_modules.iter().any(|name| name == module)
}

/// Settings › Modules (plan 6.35): the eight modules, Core and Safety always
/// on, each with the finer switches it holds (plan 6.9's, kept as they were).
pub(super) fn module_cards(settings: &deck_core::deck::Settings) -> Vec<ModuleCard> {
    use deck_core::modules::{is_on, MODULES};
    let finer = |id: &str, name: &str, line: &str, on: bool| FinerSwitch {
        id: id.into(),
        name: name.into(),
        line: line.into(),
        on,
        // A page's switch has Open beside it while the page shows (plan 6.108)
        page: deck_core::pages::of_switch(id)
            .filter(|page| deck_core::pages::shows(settings, page))
            .map_or("", |page| page.id)
            .into(),
        inside: deck_core::modules::inside(id).is_some_and(|outer| outer != "obs"),
    };
    MODULES
        .iter()
        .map(|module| {
            let switches = match module.id {
                "safety" => vec![finer(
                    "guard",
                    "Mic Guard",
                    "Talking while muted, a silent mic",
                    settings.mic_guard.on,
                )],
                // In the sidebar's order (plan 6.108); Chat on your screen sits inside Chat
                // and shows while Chat is on, and so does Giveaway, which takes entries from chat
                "streaming" => [
                    ("obs", "Scenes, recording, the check", settings.use_obs),
                    (
                        "plan",
                        "Your show's parts in order",
                        !hidden(settings, "plan"),
                    ),
                    ("chat", "Twitch, YouTube, Kick", !hidden(settings, "chat")),
                    (
                        "overlay",
                        "See-through chat over your games",
                        !hidden(settings, "overlay"),
                    ),
                    (
                        "giveaway",
                        "Entries from chat and a fair draw",
                        !hidden(settings, "giveaway"),
                    ),
                    (
                        "chapters",
                        "Each stream's chapters and clips",
                        !hidden(settings, "chapters"),
                    ),
                ]
                .into_iter()
                .filter(|(id, _, _)| {
                    deck_core::modules::inside(id) != Some("chat") || !hidden(settings, "chat")
                })
                .map(|(id, line, on)| finer(id, deck_core::modules::switch_name(id), line, on))
                .collect(),
                "work" => vec![finer(
                    "alerts",
                    "Alerts",
                    "Reminders by the clock",
                    !hidden(settings, "alerts"),
                )],
                "gaming" => vec![finer(
                    "games",
                    "Over games",
                    "Mini deck and mic light",
                    !hidden(settings, "games"),
                )],
                "everyday" => vec![finer(
                    "shortcuts",
                    "Shortcuts",
                    "Keys on this keyboard",
                    !hidden(settings, "shortcuts"),
                )],
                _ => Vec::new(),
            };
            ModuleCard {
                id: module.id.into(),
                name: module.name.into(),
                line: module.line.into(),
                icon: module_icon(module.id).into(),
                on: is_on(settings, module.id),
                locked: module.always_on,
                finer: model(switches),
                hides: module_hides(settings, module.id, module.always_on).into(),
            }
        })
        .collect()
}

/// What switching a module off does to the decks (final design): "Off hides 12 keys" while
/// it is on, "12 keys hidden" while it is off; nothing when no key needs it.
pub(super) fn module_hides(settings: &deck_core::deck::Settings, id: &str, locked: bool) -> String {
    let count = deck_core::modules::keys_needing(settings, id);
    let keys = if count == 1 {
        "1 key".to_string()
    } else {
        format!("{count} keys")
    };
    match (locked, count, deck_core::modules::is_on(settings, id)) {
        (true, ..) | (_, 0, _) => String::new(),
        (_, _, true) => format!("Off hides {keys}"),
        (_, _, false) => format!("{keys} hidden"),
    }
}

/// Each module's outline icon.
pub(super) fn module_icon(id: &str) -> &'static str {
    match id {
        "core" => "M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z",
        "safety" => "M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z",
        "streaming" => "M5 4h14a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z M8 20h8 M12 16v4",
        "sounds" => "M11 5L6 9H2v6h4l5 4z M15.5 8.5a5 5 0 0 1 0 7 M19 5a10 10 0 0 1 0 14",
        "gaming" => "M6 11h4 M8 9v4 M15 12h.01 M18 10h.01 M17.3 5H6.7a4 4 0 0 0-3.9 3.6L2 15a3 3 0 0 0 5.2 2.1L9 15h6l1.8 2.1A3 3 0 0 0 22 15l-.8-6.4A4 4 0 0 0 17.3 5z",
        "work" => "M3 7h18v13H3z M8 7V5a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2 M3 12h18",
        "editing" => "M6 9a3 3 0 1 0 0-6 3 3 0 0 0 0 6z M6 21a3 3 0 1 0 0-6 3 3 0 0 0 0 6z M20 4L8.1 15.9 M14.5 14.5L20 20 M8.1 8.1L12 12",
        _ => "M3 7h18v10H3z M7 11h.01 M11 11h.01 M15 11h.01 M8 14h8",
    }
}

/// Where another app is, for Settings › Other streaming apps.
pub(super) fn connection(settings: &deck_core::deck::Settings, name: &str) -> SharedString {
    settings
        .connections
        .get(name)
        .map_or("", String::as_str)
        .into()
}

pub(super) fn settings_model(view: &View) -> SettingsModel {
    let settings = &view.settings;
    let (mic, desktop) = sound_sources(view);
    let safe = setup::safe_scene(settings);
    let mut scenes = vec![SharedString::from(NO_SCENE)];
    if let Some(safe) = &safe {
        if !view.names.scenes.contains(safe) {
            scenes.push(safe.as_str().into());
        }
    }
    scenes.extend(
        view.names
            .scenes
            .iter()
            .map(|s| SharedString::from(s.as_str())),
    );
    let guard = &settings.mic_guard;
    let mut sources = vec![SharedString::from(OBS_OWN_MIC)];
    if !guard.source.is_empty() && !view.names.sources.contains(&guard.source) {
        sources.push(guard.source.as_str().into());
    }
    sources.extend(
        view.names
            .sources
            .iter()
            .map(|s| SharedString::from(s.as_str())),
    );
    let watched: Vec<&str> = [mic.as_str(), desktop.as_str()]
        .into_iter()
        .filter(|name| !name.is_empty())
        .collect();
    let level = view.mic_level;
    let mut plan_scenes = vec![SharedString::from(NO_SCENE)];
    plan_scenes.extend(
        view.names
            .scenes
            .iter()
            .map(|s| SharedString::from(s.as_str())),
    );
    for part in &settings.plan {
        if !part.scene.is_empty() && !view.names.scenes.contains(&part.scene) {
            plan_scenes.push(part.scene.as_str().into());
        }
    }
    let plan: Vec<PlanRow> = settings
        .plan
        .iter()
        .map(|part| PlanRow {
            name: part.name.as_str().into(),
            minutes: part.minutes.to_string().into(),
            scene: part.scene.as_str().into(),
        })
        .collect();
    let (plan_now, plan_next, _) = super::home_widgets::plan_words(view);
    let mut m = SettingsModel {
        plan: model(plan),
        plan_now: plan_now.into(),
        plan_next: plan_next.into(),
        plan_scenes: model(plan_scenes),
        name: settings.me_name.as_str().into(),
        me_color: settings.me_color.as_str().into(),
        has_picture: me_picture(settings).is_some(),
        picture: me_picture(settings).unwrap_or_default(),
        chat_twitch: settings.chat_twitch.as_str().into(),
        chat_youtube: settings.chat_youtube.as_str().into(),
        chat_kick: settings.chat_kick.as_str().into(),
        vmix_at: connection(settings, "vmix"),
        vmix_safe: connection(settings, "vmix.safe"),
        streamlabs_safe: connection(settings, "streamlabs.safe"),
        streamlabs_at: connection(settings, "streamlabs"),
        streamlabs_token: connection(settings, "streamlabs.token"),
        elgato_at: connection(settings, "elgato"),
        homeassistant_at: connection(settings, "homeassistant"),
        homeassistant_token: connection(settings, "homeassistant.token"),
        hue_at: connection(settings, "hue"),
        calendar_link: settings.calendar_link.as_str().into(),
        calendar_words: calendar_words(view).into(),
        calendar_problem: !view.calendar_problem.is_empty(),
        hue_paired: settings.connections.contains_key("hue.token"),
        pairing_hue: view.pairing_hue,
        obs_words: view.obs.words.as_str().into(),
        obs_found: crate::words::obs_found(&view.state, view.obs.connected).into(),
        // A password OBS said no to: said beside the password box too (final design)
        obs_password_problem: !view.obs.connected && view.obs.words.contains("password"),
        obs_connected: view.obs.connected,
        uses_obs: settings.use_obs,
        uses: model(
            SETUP_USES
                .iter()
                .map(|id| UseChoice {
                    id: (*id).into(),
                    name: deck_core::deck::use_name(id).into(),
                    on: settings.uses.iter().any(|u| u == id),
                    icon: module_icon(id).into(),
                    // "Work" stands for Work and meetings on the small card
                    line: if *id == "work" {
                        "Meetings, calls, focus and reminders".into()
                    } else {
                        deck_core::modules::module(id)
                            .map_or("", |module| module.line)
                            .into()
                    },
                })
                .collect(),
        ),
        picked_any: !settings.uses.is_empty(),
        streaming: settings.uses.iter().any(|u| u == "streaming"),
        // A safe scene to suggest, while none of OBS's scenes is picked (plan 6.71)
        safe_suggest: match &safe {
            Some(scene) if view.names.scenes.contains(scene) => SharedString::new(),
            _ => setup::suggest_safe_scene(&view.names.scenes)
                .unwrap_or_default()
                .into(),
        },
        safe_scene: safe.unwrap_or_else(|| NO_SCENE.into()).into(),
        scenes: model(scenes),
        hotkeys: model(
            crate::shortcuts::ALL
                .iter()
                .chain(crate::shortcuts::IN_WINDOW)
                .map(|(keys, what, place)| HotkeyRow {
                    keys: (*keys).into(),
                    what: (*what).into(),
                    place: (*place).into(),
                })
                .collect(),
        ),
        file: FILE.with(|file| file.borrow().clone()).into(),
        panel: PANEL.with(|panel| panel.borrow().clone()).into(),
        phones: view.phones.len() as i32,
        ..Default::default()
    };
    fill_app_choices(&mut m, view, &mic);
    fill_look(&mut m, view);
    super::modes::fill(&mut m, view);
    fill_modules(&mut m, view);
    fill_colours(&mut m, view);
    fill_mic_guard(&mut m, view, &mic, &desktop, sources, &watched, level);
    fill_files(&mut m);
    m
}

/// The app's own choices: alerts, starting with Windows, updates, the mini deck and reports.
fn fill_app_choices(m: &mut SettingsModel, view: &View, mic: &str) {
    let settings = &view.settings;
    m.mute_mic = !mic.is_empty() && setup::panic_mutes(settings, mic);
    m.ask_first = settings.panic_ask_first;
    m.alert_obs = settings.alert_obs;
    m.start_windows = view.starts_with_windows;
    m.check_updates = settings.check_updates;
    m.beta_updates = settings.beta_updates;
    // An app with boxes above says its answer under them; OBS and the call apps in the list
    let has_boxes = |name: &str| deck_apps::APPS.iter().any(|app| app.name == name);
    let answers = |boxes: bool| {
        model(
            view.app_checks
                .iter()
                .filter(|check| has_boxes(&check.name) == boxes)
                .map(|check| CheckRow {
                    label: check.name.as_str().into(),
                    words: check.words.as_str().into(),
                    ok: check.ok,
                })
                .collect(),
        )
    };
    m.app_checks = answers(false);
    m.app_answers = answers(true);
    m.checking_apps = view.checking_apps;
    m.log_keep = words::log_keep_words(settings.log_days).into();
    m.update = view
        .update
        .as_deref()
        .map(|version| format!("Version {version} is ready"))
        .unwrap_or_default()
        .into();
    m.update_checked = words::update_checked_words(
        settings.check_updates,
        view.update_checked,
        view.update_unreached,
        chrono::Local::now(),
    )
    .into();
    m.alert_clips = settings.alert_clips;
    m.mini_deck = settings.mini_deck;
    m.chat_overlay = crate::chat_overlay::show_words(&settings.chat_overlay).into();
    m.chat_overlay_opacity = format!("{}%", settings.chat_overlay_opacity).into();
    m.chat_overlay_text = crate::chat_overlay::size_words(&settings.chat_overlay_text).into();
    m.chat_channels = [
        &settings.chat_twitch,
        &settings.chat_youtube,
        &settings.chat_kick,
    ]
    .iter()
    .any(|c| !c.trim().is_empty());
    m.mini_see_through = settings.mini_see_through;
    let pages = &settings.profile().pages;
    m.mini_pages = model(pages.iter().map(|p| p.name.as_str().into()).collect());
    m.mini_page = pages
        .iter()
        .find(|p| p.id == settings.mini_page)
        .or_else(|| pages.first())
        .map(|p| p.name.as_str())
        .unwrap_or_default()
        .into();
    m.suggestions = !settings.suggestions_off;
    m.tips_on = !settings.tips_off;
    m.quiet_mode = settings.quiet_mode;
    m.favourites_stopped = view.usage.stopped();
    m.offers = model(
        deck_core::suggest::offers(
            &view.usage,
            &view.settings,
            view.recaps.first(),
            crate::engine::Engine::day_now(),
            crate::words::live_any(&view.state),
        )
        .into_iter()
        .map(|offer| OfferRow {
            kind: offer.kind.into(),
            title: offer.title.into(),
            why: offer.why.into(),
            act: offer.act.into(),
        })
        .collect(),
    );
    m.done = model(
        view.usage
            .done
            .iter()
            .map(|done| slint::SharedString::from(done.words.as_str()))
            .collect(),
    );
    m.counted = words::counted(&view.usage).into();
    m.report_on = settings.test_report;
    m.report_rows = model(
        view.report
            .rows()
            .into_iter()
            .map(|(label, value)| ReportRow {
                label: label.into(),
                value: value.into(),
            })
            .collect(),
    );
    m.mic_light =
        crate::mic_light::words_for(&crate::mic_light::SHOW_WORDS, &settings.mic_light).into();
    m.mic_light_at =
        crate::mic_light::words_for(&crate::mic_light::CORNER_WORDS, &settings.mic_light_at).into();
    m.countdown = words::countdown_words(settings.countdown).into();
    m.effects = words::effects_words(&settings.effects).into();
    m.on_close = words::close_words(&settings.on_close).into();
    m.effects_note = words::effects_note(&settings.effects, pc_asks_light()).into();
    m.saver_on_battery = settings.saver_on_battery;
    m.battery_note = words::battery_note(view).into();
    m.scene_pictures = settings.scene_pictures;
    m.tones = settings.tones;
    m.reduce_motion = settings.reduce_motion;
}

/// How the app looks: the look, the accent, the cards and the text size.
fn fill_look(m: &mut SettingsModel, view: &View) {
    let settings = &view.settings;
    m.look = if settings.look == "system" {
        "System".into()
    } else {
        crate::looks::look(&settings.look).name.into()
    };
    m.glow = settings.glow;
    m.festive = settings.festive;
    m.festive_level = match (settings.festive, settings.festive_calm) {
        (false, _) => "Off",
        (true, true) => "Calm",
        (true, false) => "Full",
    }
    .into();
    m.festive_season = deck_core::season::in_window(deck_core::season::today());
    m.accent =
        crate::looks::accent_for(&settings.accent, settings.accent_hue, settings.accent_light)
            .0
            .name
            .into();
    m.contrast = crate::looks::contrast_words(&settings.contrast).into();
    m.key_style = crate::looks::key_style_words(&settings.key_style).into();
    m.key_shape = deck_core::looks::KEY_SHAPES
        .iter()
        .find(|(id, _)| *id == settings.key_shape)
        .map_or("Rounded", |(_, name)| *name)
        .into();
    m.key_spacing = deck_core::looks::KEY_SPACINGS
        .iter()
        .find(|(id, _)| *id == settings.key_spacing)
        .map_or("Normal", |(_, name)| *name)
        .into();
    m.look_on_phones = settings.look_on_phones;
    m.windows_bar = settings.windows_bar;
    // System first (plan 4.20), then AMOLED, Light and Dark (owner, 11 Dec)
    m.look_cards = model({
        let rgb = |c: crate::looks::Rgb| slint::Color::from_argb_encoded(0xFF00_0000 | c);
        std::iter::once("system")
            .chain(crate::looks::SHOWN_LOOKS)
            .map(|id| {
                let look = crate::looks::resolve(id, false);
                LookCard {
                    name: if id == "system" {
                        "System".into()
                    } else {
                        look.name.into()
                    },
                    system: id == "system",
                    bg: rgb(look.bg),
                    side: rgb(look.sidebar.0),
                    card: rgb(look.card.0),
                    text: rgb(look.text),
                    muted: rgb(look.text_2),
                }
            })
            .collect()
    });
    m.accent_dots = model(
        crate::looks::ACCENTS
            .iter()
            .map(|accent| AccentDot {
                name: accent.name.into(),
                tint: slint::Color::from_argb_encoded(0xFF00_0000 | accent.accent),
            })
            .collect(),
    );
    m.ready_pictures = model(
        deck_core::pictures::READY_MADE
            .iter()
            .map(|(id, name, _)| ReadyPicture {
                id: (*id).into(),
                name: (*name).into(),
                path: deck_core::pictures::ready_made_path(id)
                    .unwrap_or_default()
                    .into(),
            })
            .collect(),
    );
    m.me_tint = slint::Color::from_argb_encoded(
        0xFF00_0000
            | crate::looks::accent_for(
                &settings.accent,
                settings.accent_hue,
                settings.accent_light,
            )
            .0
            .accent,
    );
    m.text_size = i32::from(settings.text_size);
}

/// Which parts of the app are switched on.
fn fill_modules(m: &mut SettingsModel, view: &View) {
    let settings = &view.settings;
    m.modules = model(module_cards(settings));
    m.show_obs = settings.use_obs;
    m.show_streaming = deck_core::modules::is_on(settings, "streaming");
    m.show_sounds = deck_core::modules::is_on(settings, "sounds");
    m.show_guard = settings.mic_guard.on;
    m.show_chat = deck_core::modules::shows(settings, "chat");
    m.show_plan = deck_core::modules::shows(settings, "plan");
    m.show_overlay = deck_core::modules::shows(settings, "overlay");
    let (waiting, trouble) = crate::chat_overlay::notes(view, std::time::Instant::now());
    m.chat_waiting = waiting.into();
    m.chat_trouble = trouble.into();
    m.show_alerts = deck_core::modules::shows(settings, "alerts");
    m.show_games = deck_core::modules::shows(settings, "games");
    m.show_shortcuts = deck_core::modules::shows(settings, "shortcuts");
}

/// The accent colours and your own colours.
fn fill_colours(m: &mut SettingsModel, view: &View) {
    let settings = &view.settings;
    m.accent_hue = f32::from(settings.accent_hue);
    m.guard_note =
        if crate::looks::accent_for(&settings.accent, settings.accent_hue, settings.accent_light).1
        {
            "Made a little darker so white words on it stay readable"
        } else {
            "White words on it are readable"
        }
        .into();
    m.own_colours = model(
        (0..9)
            .map(|i| {
                slint::Color::from_argb_encoded(
                    0xFF00_0000
                        | crate::looks::own_accent(175.0 + f64::from(i) * 20.0)
                            .0
                            .accent,
                )
            })
            .collect(),
    );
    m.own_hex = format!(
        "#{:06X}",
        crate::looks::own_accent_at(f64::from(settings.accent_hue), settings.accent_light)
            .0
            .accent
    )
    .into();
    m.own_grid = model(
        (0..6)
            .flat_map(|row| {
                (0..9).map(move |column| {
                    let hue = 175 + column * 20;
                    let light = crate::looks::own_shades(f64::from(hue))[row];
                    OwnCell {
                        colour: slint::Color::from_argb_encoded(
                            0xFF00_0000
                                | crate::looks::own_accent_at(f64::from(hue), light).0.accent,
                        ),
                        hue,
                        light: i32::from(light),
                    }
                })
            })
            .collect(),
    );
    m.accent_light = i32::from(settings.accent_light);
    m.looks = model(
        crate::looks::LOOKS
            .iter()
            .map(|look| look.name.into())
            .collect(),
    );
    m.accents = model(
        crate::looks::ACCENTS
            .iter()
            .map(|accent| accent.name.into())
            .chain(std::iter::once("Your own".into()))
            .collect(),
    );
}

/// The panic button and the mic guard: what they watch and how loud it is.
fn fill_mic_guard(
    m: &mut SettingsModel,
    view: &View,
    mic: &str,
    desktop: &str,
    sources: Vec<SharedString>,
    watched: &[&str],
    level: Option<f64>,
) {
    let settings = &view.settings;
    let guard = &settings.mic_guard;
    m.mic = mic.into();
    m.mute_desktop = !desktop.is_empty() && setup::panic_mutes(settings, desktop);
    m.desktop = desktop.into();
    m.other_steps = model(panic_list(settings, watched, !desktop.is_empty()));
    m.panic_after = setup::other_panic_steps(settings, watched)
        .iter()
        .filter(|(index, _)| !panic_at_once(settings, *index))
        .count() as i32;
    m.panic_kinds = model(setup::panic_kinds().into_iter().map(Into::into).collect());
    m.panic_kind_needs = model(
        setup::panic_kind_needs()
            .into_iter()
            .map(Into::into)
            .collect(),
    );
    m.guard_on = guard.on;
    m.guard_source = if guard.source.is_empty() {
        OBS_OWN_MIC.into()
    } else {
        guard.source.as_str().into()
    };
    m.sources = model(sources);
    m.silent = setup::minutes_words(guard.silent_minutes).into();
    m.silent_choices = model(
        setup::SILENT_MINUTES
            .iter()
            .map(|m| setup::minutes_words(*m).into())
            .collect(),
    );
    m.talk = setup::seconds_words(guard.talk_seconds).into();
    m.talk_choices = model(
        setup::TALK_SECONDS
            .iter()
            .map(|s| setup::seconds_words(*s).into())
            .collect(),
    );
    m.threshold = setup::threshold_share(settings) as f32;
    m.level = level.map(setup::level_share).unwrap_or(0.0) as f32;
    m.level_shown = level.is_some();
    m.hears = level.is_some_and(|db| db >= guard.threshold_db);
}

/// What a settings file brings in, and the backups.
fn fill_files(m: &mut SettingsModel) {
    m.incoming = model(INCOMING.with(|incoming| {
        incoming
            .borrow()
            .as_ref()
            .map(|incoming| incoming.summary.iter().map(|line| line.into()).collect())
            .unwrap_or_default()
    }));
    m.incoming_modules = INCOMING
        .with(|incoming| {
            incoming
                .borrow()
                .as_ref()
                .map(deck_core::share::modules_words)
                .unwrap_or_default()
        })
        .into();
    m.incoming_check = model(INCOMING.with(|incoming| {
        incoming
            .borrow()
            .as_ref()
            .map(|incoming| incoming.to_check.iter().map(|line| line.into()).collect())
            .unwrap_or_default()
    }));
    m.backups = model(BACKUPS.with(|backups| {
        backups
            .borrow()
            .iter()
            .map(|backup| {
                let kind = match (&backup.before, backup.auto) {
                    (Some(version), _) => format!("Before version {version}"),
                    (None, true) => "Automatic".into(),
                    (None, false) => "Yours".into(),
                };
                format!("{} · {kind}", backup.when).into()
            })
            .collect()
    }));
}

/// Change one setting on a copy of the settings in use, and save it at once.
pub(super) fn change_setting(
    engine: &Engine,
    change: impl FnOnce(&mut deck_core::deck::Settings) -> Result<(), String>,
) {
    // As they are now, not as last drawn: a phone may have changed one a moment ago
    let mut settings = engine.settings();
    let saved = change(&mut settings).and_then(|()| engine.save_settings(settings));
    if let Err(problem) = saved {
        engine.tell(false, problem);
    }
}

pub(super) fn connect_settings(window: &AppWindow, engine: &Engine) {
    PICTURES.with(|pictures| pictures.borrow_mut().0 = engine.folder().to_path_buf());
    let file = engine.folder().join(deck_core::store::DECK_FILE);
    FILE.with(|shown| *shown.borrow_mut() = file.display().to_string());
    let panel = crate::panel::key_in(engine.folder())
        .map(|key| key.address(crate::panel::PORT))
        .unwrap_or_default();
    PANEL.with(|shown| *shown.borrow_mut() = panel);
    connect_deck_files(window, engine);
    let doing = engine.clone();
    let weak = window.as_weak();
    window.on_settings_shown(move |shown| {
        if shown {
            doing.fetch_names(); // OBS's scenes and sources, for the choices
            read_backups(&doing);
            if let Some(window) = weak.upgrade() {
                redraw_settings(&window);
            }
        }
        LEVEL_ON.with(|on| on.borrow_mut().1 = shown);
        doing.watch_level(LEVEL_ON.with(|on| on.borrow().0 || on.borrow().1));
    });
    let doing = engine.clone();
    window.on_home_shown(move |shown| {
        // Home shows the level only while Mic Guard is on: OBS sends its meter then anyway
        let shown = shown && doing.snapshot().settings.mic_guard.on;
        LEVEL_ON.with(|on| on.borrow_mut().0 = shown);
        doing.watch_level(LEVEL_ON.with(|on| on.borrow().0 || on.borrow().1));
    });
    // Home is the first page: its mic level is read from the start, with Mic Guard on
    if engine.snapshot().settings.mic_guard.on {
        engine.watch_level(true);
    } else {
        LEVEL_ON.with(|on| on.borrow_mut().0 = false);
    }
    connect_you(window, engine);
    connect_palette(window, engine);
    connect_look(window, engine);
    connect_window_buttons(window);
    connect_layout(window, engine);
    connect_key_look(window, engine);
    connect_app_choices(window, engine);
    connect_suggestions(window, engine);
    connect_reminders(window, engine);
    connect_calendar(window, engine);
    connect_panic(window, engine);
    connect_plan(window, engine);
    connect_mic_guard(window, engine);
    connect_forget(window, engine);
}

/// Your name and picture, the connection to OBS and the apps' Check.
fn connect_you(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_set_name(move |name| {
        change_setting(&doing, |s| setup::set_name(s, &name));
        doing.tell(true, "Name saved");
    });
    let doing = engine.clone();
    window.on_set_me_color(move |color| change_setting(&doing, |s| setup::set_me_color(s, &color)));
    let doing = engine.clone();
    window.on_pick_picture(move || {
        #[cfg(windows)]
        if let Some(file) = rfd::FileDialog::new()
            .add_filter("Pictures", &["png", "jpg", "jpeg"])
            .pick_file()
        {
            match doing.add_picture(&file) {
                Ok(icon) => {
                    change_setting(&doing, |s| setup::set_me_picture(s, &icon));
                    doing.tell(true, "Picture saved");
                }
                Err(problem) => doing.tell(false, problem),
            }
        }
        #[cfg(not(windows))]
        let _ = &doing;
    });
    let doing = engine.clone();
    window.on_pick_ready(move |id| match doing.ready_picture(&id) {
        Ok(icon) => {
            change_setting(&doing, |s| setup::set_me_picture(s, &icon));
            doing.tell(true, "Picture saved");
        }
        Err(problem) => doing.tell(false, problem),
    });
    let doing = engine.clone();
    window.on_remove_picture(move || {
        change_setting(&doing, |s| setup::set_me_picture(s, ""));
        doing.tell(true, "Picture removed");
    });
    let doing = engine.clone();
    window.on_set_connection(move |name, text| {
        change_setting(&doing, |s| setup::set_connection(s, &name, &text));
    });
    let doing = engine.clone();
    window.on_check_apps(move || doing.check_apps());
    let doing = engine.clone();
    window.on_pair_hue(move || doing.pair_hue());
    let doing = engine.clone();
    window.on_set_chat(move |site, text| {
        change_setting(&doing, |s| setup::set_chat(s, &site, &text));
    });
    let doing = engine.clone();
    window.on_toggle_use(move |id| {
        change_setting(&doing, |s| {
            deck_core::deck::toggle_use(s, &id);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_use_obs(move |on| {
        change_setting(&doing, |s| {
            s.use_obs = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_look_for_obs(move || doing.look_for_obs());
    let doing = engine.clone();
    window.on_set_password(move |password| {
        if password.trim().is_empty() {
            return;
        }
        match doing.set_obs_password(&password) {
            Ok(()) => doing.tell(true, "Trying OBS with that password"),
            Err(error) => doing.tell(false, format!("Couldn't keep the password: {error}")),
        }
    });
    let doing = engine.clone();
    window.on_set_safe_scene(move |scene| {
        let scene = (scene.as_str() != NO_SCENE).then_some(scene.to_string());
        change_setting(&doing, |s| {
            setup::set_safe_scene(s, scene.as_deref());
            Ok(())
        })
    });
}

/// Ctrl+K: finding and running anything.
fn connect_palette(window: &AppWindow, engine: &Engine) {
    let weak = window.as_weak();
    window.on_palette_find(move |typed| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let found = LATEST.with(|latest| {
            PICKED.with(|picked| crate::palette::find(&latest.borrow(), &typed, &picked.borrow()))
        });
        window.set_palette_items(model(
            found
                .into_iter()
                .map(|item| PaletteItem {
                    label: item.label.into(),
                    kind: item.kind.into(),
                    id: item.id.into(),
                })
                .collect(),
        ));
    });
    let doing = engine.clone();
    let weak = window.as_weak();
    window.on_palette_run(move |id| {
        let id = id.as_str();
        PICKED.with(|picked| crate::palette::remember(&mut picked.borrow_mut(), id));
        if let Some((category, name)) = crate::palette::setting_of(id) {
            // Settings opens on that row, lit for a moment
            if let Some(window) = weak.upgrade() {
                window.set_settings_category(category);
                // Where the last one was doesn't count: the page may have closed while it was lit
                let found = window.global::<FoundSetting>();
                found.set_y(-1.0);
                found.set_name("".into());
                found.set_name(name.into());
            }
        } else if id == "panic" {
            doing.panic();
        } else if id == "undo" {
            doing.undo();
        } else if let Some(name) = id.strip_prefix("deck:") {
            doing.use_deck(name);
        } else if let Some(key) = id.strip_prefix("key:") {
            if let Some(window) = weak.upgrade() {
                super::press_or_ask(&window, &doing, key);
            }
        } else if let Some(key) = id.strip_prefix("snippet:") {
            doing.copy_snippet(key);
        } else if let Some(scene) = id.strip_prefix("scene:") {
            doing.show_scene(scene);
        } else if let Some(sound) = id.strip_prefix("sound:") {
            doing.play_sound(sound);
        } else if let Some(routine) = id.strip_prefix("routine:") {
            doing.run_routine(routine, crate::engine::routines_words::TRIED);
        }
    });
}

/// Look and feel: the look, accent, pictures, tones and motion.
fn connect_look(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_set_look(move |name| {
        change_setting(&doing, |s| {
            s.look = crate::looks::look_id(&name).to_string();
            // A look made as a set brings its own accent; leaving one puts Orange back
            if let Some(accent) = crate::looks::look(&s.look).accent {
                s.accent = accent.to_string();
            } else if crate::looks::LOOKS
                .iter()
                .any(|l| l.accent == Some(s.accent.as_str()))
            {
                s.accent = "orange".to_string();
            }
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_accent(move |name| {
        change_setting(&doing, |s| {
            s.accent = crate::looks::accent_id(&name).to_string();
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_scene_pictures(move |on| {
        change_setting(&doing, |s| {
            s.scene_pictures = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_tones(move |on| {
        change_setting(&doing, |s| {
            s.tones = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_reduce_motion(move |on| {
        change_setting(&doing, |s| {
            s.reduce_motion = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_glow(move |on| {
        change_setting(&doing, |s| {
            s.glow = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_festive(move |on| {
        change_setting(&doing, |s| {
            s.festive = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_festive_level(move |level| {
        change_setting(&doing, |s| {
            s.festive = level != "Off";
            s.festive_calm = level == "Calm";
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_look_on_phones(move |on| {
        change_setting(&doing, |s| {
            s.look_on_phones = on;
            Ok(())
        })
    });
}

/// The window's own buttons: minimise, maximise, close, resize and drag.
fn connect_window_buttons(window: &AppWindow) {
    // The window's own buttons in the top bar (plan 6.6): the same as Windows' own
    let shown = window.as_weak();
    window.on_minimize_window(move || {
        if let Some(window) = shown.upgrade() {
            window.window().set_minimized(true);
        }
    });
    let shown = window.as_weak();
    window.on_toggle_maximize(move || {
        if let Some(window) = shown.upgrade() {
            let now = window.window().is_maximized();
            window.window().set_maximized(!now);
            window.set_maximized(!now);
        }
    });
    let shown = window.as_weak();
    window.on_window_resized(move || {
        if let Some(window) = shown.upgrade() {
            window.set_maximized(window.window().is_maximized());
        }
    });
    // Close asks the same as Windows' close: keep running in the tray, or quit (module 69)
    let shown = window.as_weak();
    window.on_close_window(move || {
        if let Some(window) = shown.upgrade() {
            window
                .window()
                .dispatch_event(slint::platform::WindowEvent::CloseRequested);
        }
    });
    let shown = window.as_weak();
    window.on_drag_window(move || {
        use slint::winit_030::WinitWindowAccessor;
        if let Some(window) = shown.upgrade() {
            window.window().with_winit_window(|winit| {
                let _ = winit.drag_window();
            });
        }
    });
}

/// Text size, modules, the Windows bar and the Deck page's layout.
fn connect_layout(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_set_text_size(move |size| {
        change_setting(&doing, |s| {
            let size = u16::try_from(size).unwrap_or(100);
            if deck_core::deck::TEXT_SIZES.contains(&size) {
                s.text_size = size;
            }
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_module(move |module, on| {
        change_setting(&doing, |s| {
            let module = module.to_string();
            s.hidden_modules.retain(|name| *name != module);
            if !on && deck_core::deck::MODULES.contains(&module.as_str()) {
                s.hidden_modules.push(module);
            }
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_turn_module(move |module, on| {
        change_setting(&doing, |s| {
            // A key's page switch (plan 6.108): on with the switch it sits inside
            if on && deck_core::modules::module(&module).is_none() {
                if !deck_core::modules::switch_name(&module).is_empty() {
                    deck_core::modules::turn_on(s, &module);
                }
                return Ok(());
            }
            let module = module.to_string();
            s.modules_off.retain(|name| *name != module);
            if !on {
                s.modules_off.push(module);
            }
            s.modules_off = deck_core::modules::clean_off(&s.modules_off);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_windows_bar(move |on| {
        change_setting(&doing, |s| {
            s.windows_bar = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_deck_panel(move |name, on| {
        change_setting(&doing, |s| {
            let name = name.to_string();
            s.deck_panels.retain(|shown| *shown != name);
            if on && deck_core::deck::DECK_PANELS.contains(&name.as_str()) {
                s.deck_panels.push(name);
            }
            // In the page's order, whatever order they were picked in
            s.deck_panels.sort_by_key(|shown| {
                deck_core::deck::DECK_PANELS
                    .iter()
                    .position(|panel| panel == shown)
            });
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_panels_below(move |below| {
        change_setting(&doing, |s| {
            s.panels_below = below;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_toggle_fold(move || {
        change_setting(&doing, |s| {
            s.sidebar_folded = !s.sidebar_folded;
            Ok(())
        })
    });
    // A sidebar group opened or closed (plan 6.108)
    let doing = engine.clone();
    window.on_set_group_open(move |group, open| {
        change_setting(&doing, |s| {
            s.closed_groups.retain(|id| *id != group.as_str());
            if !open {
                s.closed_groups.push(group.to_string());
            }
            Ok(())
        })
    });
}

/// How keys look: style, contrast, accent and effects.
fn connect_key_look(window: &AppWindow, engine: &Engine) {
    connect_shape_and_art(window, engine);
    let doing = engine.clone();
    window.on_set_key_style(move |words| {
        change_setting(&doing, |s| {
            s.key_style = crate::looks::key_style_level(&words).to_string();
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_contrast(move |words| {
        change_setting(&doing, |s| {
            s.contrast = crate::looks::contrast_level(&words).to_string();
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_accent_hue(move |hue| {
        let hue = hue.round().clamp(175.0, 335.0) as u16;
        change_setting(&doing, |s| {
            s.accent_hue = hue;
            s.accent_light = 0;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_accent_shade(move |hue, light| {
        change_setting(&doing, |s| {
            s.accent_hue = u16::try_from(hue.clamp(175, 335)).unwrap_or(260);
            s.accent_light = u8::try_from(light.clamp(10, 80)).unwrap_or(0);
            Ok(())
        });
    });
    let doing = engine.clone();
    window.on_set_accent_hex(move |text| {
        let Some((hue, moved)) = crate::looks::hue_from_hex(&text) else {
            doing.tell(
                false,
                "That isn't a colour code. Type six letters and numbers, like #3B82F6",
            );
            return;
        };
        change_setting(&doing, |s| {
            s.accent_hue = hue;
            s.accent_light = 0;
            Ok(())
        });
        if moved {
            doing.tell(
                true,
                "Red and green are kept for live and on, so this is the nearest colour",
            );
        }
    });
    let doing = engine.clone();
    window.on_set_effects(move |words| {
        change_setting(&doing, |s| {
            s.effects = words::effects_choice(&words).to_string();
            Ok(())
        })
    });
}

/// The app's choices: countdown, closing, alerts, updates, logs, the mini deck and the mic light.
/// Settings › Suggestions (final design, "Suggestions you control").
fn connect_suggestions(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_offer_take(move |at| {
        if let Ok(at) = usize::try_from(at) {
            doing.take_suggestion(at);
        }
    });
    let doing = engine.clone();
    window.on_offer_not_now(move || doing.favourites_not_now());
    let doing = engine.clone();
    window.on_offer_never(move |kind| doing.never_suggest(&kind));
    let doing = engine.clone();
    window.on_done_undo(move |at| {
        if let Ok(at) = usize::try_from(at) {
            doing.undo_suggestion(at);
        }
    });
    let doing = engine.clone();
    window.on_set_learning(move |on| doing.set_learning(on));
}

fn connect_app_choices(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_set_countdown(move |words| {
        change_setting(&doing, |s| {
            s.countdown = words::countdown_seconds(&words);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_on_close(move |words| {
        change_setting(&doing, |s| {
            s.on_close = words::close_choice(&words).to_string();
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_alert_obs(move |on| {
        change_setting(&doing, |s| {
            s.alert_obs = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_start_windows(move |on| doing.set_start_with_windows(on));
    let doing = engine.clone();
    window.on_set_check_updates(move |on| {
        change_setting(&doing, |s| {
            s.check_updates = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_beta_updates(move |on| {
        change_setting(&doing, |s| {
            s.beta_updates = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_open_download(move || doing.open_download());
    let opening = engine.clone();
    window.on_open_windows_notifications(move || opening.open_windows_notifications());
    let doing = engine.clone();
    window.on_set_log_keep(move |words| {
        if let Err(problem) = doing.set_log_days(words::log_keep_days(&words)) {
            doing.tell(false, problem);
        }
    });
    let doing = engine.clone();
    window.on_set_alert_clips(move |on| {
        change_setting(&doing, |s| {
            s.alert_clips = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_mini_deck(move |on| {
        change_setting(&doing, |s| {
            s.mini_deck = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_suggestions(move |on| {
        change_setting(&doing, |s| {
            s.suggestions_off = !on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_forget_counts(move || doing.forget_counts());
    let doing = engine.clone();
    window.on_set_test_report(move |on| {
        change_setting(&doing, |s| {
            s.test_report = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_copy_report(move || doing.copy_report());
    let doing = engine.clone();
    window.on_clear_report(move || doing.clear_report());
    let doing = engine.clone();
    window.on_favourites_move(move || doing.move_favourites());
    let doing = engine.clone();
    window.on_favourites_not_now(move || doing.favourites_not_now());
    let doing = engine.clone();
    let weak = window.as_weak();
    window.on_set_all_tools(move |on| {
        change_setting(&doing, |s| {
            s.edit_all_tools = on;
            Ok(())
        });
        // The deck being edited holds a copy of its own: it learns this too
        if let Some(window) = weak.upgrade() {
            super::deck::all_tools(&window, on);
        }
    });
    connect_floats(window, engine);
}

/// What floats over other windows: chat, the mini deck and the mic light.
fn connect_floats(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_set_chat_overlay(move |words| {
        change_setting(&doing, |s| {
            s.chat_overlay = crate::chat_overlay::show_choice(&words).into();
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_chat_overlay_opacity(move |words| {
        change_setting(&doing, |s| {
            s.chat_overlay_opacity = words.trim_end_matches('%').parse().unwrap_or(85);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_chat_overlay_text(move |words| {
        change_setting(&doing, |s| {
            s.chat_overlay_text = words.to_lowercase();
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_mini_see_through(move |on| {
        change_setting(&doing, |s| {
            s.mini_see_through = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_mini_page(move |name| {
        change_setting(&doing, |s| {
            let id = s
                .profile()
                .pages
                .iter()
                .find(|p| p.name == name.as_str())
                .map(|p| p.id.clone())
                .ok_or("That page isn't there any more")?;
            s.mini_page = id;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_mic_light(move |words| {
        change_setting(&doing, |s| {
            s.mic_light = crate::mic_light::id_for(&crate::mic_light::SHOW_WORDS, &words).into();
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_mic_light_at(move |words| {
        change_setting(&doing, |s| {
            s.mic_light_at =
                crate::mic_light::id_for(&crate::mic_light::CORNER_WORDS, &words).into();
            Ok(())
        })
    });
}

/// Panic's steps and Ask first.
fn connect_panic(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_set_ask_first(move |on| {
        change_setting(&doing, |s| {
            s.panic_ask_first = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_mute_mic(move |on| {
        let (mic, _) = LATEST.with(|latest| sound_sources(&latest.borrow()));
        let mic = if mic.is_empty() {
            "Mic/Aux".to_string()
        } else {
            mic
        };
        change_setting(&doing, |s| {
            setup::set_panic_mute(s, &mic, on);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_panic_start(move |kind| {
        let ((mic, desktop), suggested) = LATEST.with(|latest| {
            let view = latest.borrow();
            (
                sound_sources(&view),
                setup::suggest_safe_scene(&view.names.scenes),
            )
        });
        let mic = if mic.is_empty() { "Mic/Aux" } else { &mic };
        change_setting(&doing, |s| {
            setup::start_panic(s, &kind, mic, &desktop, suggested.as_deref());
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_mute_desktop(move |on| {
        let (_, desktop) = LATEST.with(|latest| sound_sources(&latest.borrow()));
        change_setting(&doing, |s| {
            setup::set_panic_mute(s, &desktop, on);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_add_panic_step(move |kind, value| {
        change_setting(&doing, |s| setup::add_panic_step(s, &kind, &value))
    });
    let doing = engine.clone();
    window.on_move_panic_step(move |index, other| {
        change_setting(&doing, |s| {
            setup::swap_panic_steps(s, index as usize, other as usize);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_remove_step(move |index| {
        change_setting(&doing, |s| {
            setup::remove_panic_step(s, index as usize);
            Ok(())
        })
    });
}

/// The stream plan.
fn connect_plan(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_plan_run(move |what| doing.run_plan(&what));
    let doing = engine.clone();
    window.on_plan_add(move || change_setting(&doing, |s| deck_core::plan::add_part(&mut s.plan)));
    let doing = engine.clone();
    window.on_plan_template(move |name| {
        let scenes = doing.snapshot().names.scenes;
        change_setting(&doing, |s| {
            s.plan = deck_core::plan::from_template(&name, &scenes)
                .ok_or("That plan isn't one we have")?;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_plan_remove(move |index| {
        change_setting(&doing, |s| {
            if (index as usize) < s.plan.len() {
                s.plan.remove(index as usize);
            }
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_plan_change(move |index, field, value| {
        change_setting(&doing, |s| {
            deck_core::plan::change_part(&mut s.plan, index as usize, &field, &value)
        })
    });
}

/// Mic Guard's settings.
fn connect_mic_guard(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_guard_on(move |on| {
        change_setting(&doing, |s| {
            setup::set_guard_on(s, on);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_guard_source(move |source| {
        let source = if source.as_str() == OBS_OWN_MIC {
            String::new()
        } else {
            source.to_string()
        };
        change_setting(&doing, |s| {
            setup::set_guard_source(s, &source);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_silent(move |words| {
        let minutes = setup::SILENT_MINUTES
            .iter()
            .copied()
            .find(|m| setup::minutes_words(*m) == words.as_str());
        if let Some(minutes) = minutes {
            change_setting(&doing, |s| setup::set_silent_minutes(s, minutes));
        }
    });
    let doing = engine.clone();
    window.on_talk(move |words| {
        let seconds = setup::TALK_SECONDS
            .iter()
            .copied()
            .find(|s| setup::seconds_words(*s) == words.as_str());
        if let Some(seconds) = seconds {
            change_setting(&doing, |s| setup::set_talk_seconds(s, seconds));
        }
    });
    let doing = engine.clone();
    window.on_threshold(move |share| {
        change_setting(&doing, |s| {
            setup::set_threshold(s, share as f64);
            Ok(())
        })
    });
}

/// Forgetting phones, and starting over.
fn connect_forget(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_forget_phones(move || {
        let gone = doing.forget_all_phones();
        doing.tell(
            true,
            if gone == 1 {
                "1 phone removed".to_string()
            } else {
                format!("{gone} phones removed")
            },
        );
    });
    let doing = engine.clone();
    window.on_start_over(move || match doing.start_over() {
        Ok(()) => doing.tell(true, "Started over: a fresh deck, and no phones"),
        Err(problem) => doing.tell(false, problem),
    });
}

/// Look and feel (final design): the keys' shape and spacing, and the accent from the
/// person's picture in Profile ("From my channel art").
fn connect_shape_and_art(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_set_key_shape(move |words| {
        change_setting(&doing, |s| {
            s.key_shape = deck_core::looks::KEY_SHAPES
                .iter()
                .find(|(_, name)| *name == words.as_str())
                .map_or("rounded", |(id, _)| *id)
                .to_string();
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_key_spacing(move |words| {
        change_setting(&doing, |s| {
            s.key_spacing = deck_core::looks::KEY_SPACINGS
                .iter()
                .find(|(_, name)| *name == words.as_str())
                .map_or("normal", |(id, _)| *id)
                .to_string();
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_accent_from_art(move || {
        let settings = LATEST.with(|latest| latest.borrow().settings.clone());
        let folder = PICTURES.with(|pictures| pictures.borrow().0.clone());
        let pixels = deck_core::pictures::id_of(&settings.me_picture)
            .and_then(|id| deck_core::pictures::still_pixels(&folder, id));
        let Some((_, _, rgba)) = pixels else {
            doing.tell(
                false,
                "Add your channel art as your picture in Settings › Profile first",
            );
            return;
        };
        let Some((hue, moved)) = deck_core::looks::hue_from_picture(&rgba) else {
            doing.tell(
                false,
                "Your picture is black, white or grey, so it has no colour to take",
            );
            return;
        };
        change_setting(&doing, |s| {
            s.accent = "custom".into();
            s.accent_hue = hue;
            s.accent_light = 0;
            Ok(())
        });
        doing.tell(
            true,
            if moved {
                "Your picture's main colour is close to red or green, kept for live and on, so this is the nearest"
            } else {
                "The accent now takes your picture's main colour"
            },
        );
    });
}

/// Settings › Tips and reminders (final design): page tips, Quiet mode, and Turn back on
/// for the favourites suggestion stopped by three Not nows.
/// Settings' calendar line: when it was last read and how many events are coming, or
/// what went wrong.
pub fn calendar_words(view: &View) -> String {
    if !view.calendar_problem.is_empty() {
        return view.calendar_problem.clone();
    }
    if view.calendar_read == 0 {
        return "Reading it…".into();
    }
    let count = view.calendar.len();
    format!(
        "At {}: {} in the next 2 days.",
        deck_core::calendar::clock(view.calendar_read),
        match count {
            0 => "nothing".to_string(),
            1 => "1 event".to_string(),
            n => format!("{n} events"),
        }
    )
}

fn connect_calendar(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_set_calendar(move |text| {
        change_setting(&doing, |s| {
            s.calendar_link = deck_core::calendar::link(&text)?;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_read_calendar(move || doing.read_calendar_now());
}

fn connect_reminders(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_set_tips(move |on| {
        change_setting(&doing, |s| {
            s.tips_off = !on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_quiet_mode(move |on| {
        change_setting(&doing, |s| {
            s.quiet_mode = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_suggestions_back_on(move || doing.suggestions_back_on());
    let doing = engine.clone();
    window.on_set_saver_on_battery(move |on| {
        change_setting(&doing, |s| {
            s.saver_on_battery = on;
            Ok(())
        })
    });
}
