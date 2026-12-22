//! Sounds: the page's list, and its buttons.

use super::*;

/// The Settings screen's switches and boxes: each change saves at once.
pub(super) fn sounds_model(view: &View) -> SoundsModel {
    let rows: Vec<SoundRow> = view
        .sounds
        .iter()
        .map(|sound| SoundRow {
            id: sound.id.as_str().into(),
            picked: is_picked(&sound.id),
            name: sound.name.as_str().into(),
            volume: sound.volume as i32,
            group: sound.group.as_str().into(),
            shown: !sound.hidden,
            fade: sound.fade,
            start: seconds(sound.start_ms).into(),
            length: match sound.plays_for_ms() {
                Some(ms) => format!("{} s", seconds(ms)),
                None => "Whole sound".into(),
            }
            .into(),
        })
        .collect();
    SoundsModel {
        rows: ModelRc::new(VecModel::from(rows)),
        master: view.sounds_master as i32,
        both: view.sounds_both,
        pads: view.sounds_pads,
        duck: view.sounds_duck,
        can_add: cfg!(windows),
        place: deck_core::sounds::sounds_where(&view.settings).into(),
        cable: match &view.sound_cable {
            _ if !view.obs.connected => "no-obs".into(),
            None => "unknown".into(),
            Some(None) => "missing".into(),
            Some(Some(name)) => name.as_str().into(),
        },
        r#where: if view.settings.sounds_on_laptop || !view.obs.connected {
            "They play on this PC's speakers"
        } else {
            if view.settings.sounds_into_mic {
                "They play into OBS, so viewers hear them, and on into your mic for calls"
            } else {
                "They play into OBS, so viewers hear them"
            }
        }
        .into(),
    }
}

/// Where a free virtual cable comes from: VB-Audio's own page for its CABLE.
pub const CABLE_SITE: &str = "https://vb-audio.com/Cable/";

/// Milliseconds as seconds with one decimal: "1.5".
pub(super) fn seconds(ms: u64) -> String {
    format!("{}.{}", ms / 1000, ms % 1000 / 100)
}

pub(super) fn connect_sounds(window: &AppWindow, engine: &Engine) {
    connect_bulk(window, engine);
    let doing = engine.clone();
    window.on_sound_add(move || {
        // Windows' own file picker; the app never looks through folders by itself
        #[cfg(windows)]
        if let Some(file) = rfd::FileDialog::new()
            .add_filter("Sounds", &deck_core::sounds::KINDS)
            .pick_file()
        {
            match doing.add_sound(&file) {
                Ok(name) => doing.tell(true, format!("Added {name}")),
                Err(problem) => doing.tell(false, problem),
            }
        }
        #[cfg(not(windows))]
        let _ = &doing;
    });
    let doing = engine.clone();
    window.on_sound_play(move |id| doing.play_sound(&id));
    let doing = engine.clone();
    window.on_sound_listen(move |id| doing.listen_to_sound(&id));
    let doing = engine.clone();
    window.on_sound_stop(move || doing.stop_sound());
    let doing = engine.clone();
    window.on_sound_volume(move |id, step| doing.change_sound_volume(&id, step as i64));
    let doing = engine.clone();
    window.on_sound_master(move |step| doing.change_sounds_master(step as i64));
    let doing = engine.clone();
    window.on_sound_rename(move |id, name| {
        if let Err(problem) = doing.rename_sound(&id, &name) {
            doing.tell(false, problem);
        }
    });
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_sound_remove(move |id| {
        if let Some(window) = weak.upgrade() {
            remove_sounds(&window, &doing, &[id.to_string()]);
        }
    });
    let doing = engine.clone();
    window.on_sound_move(move |id, to| {
        if let Ok(to) = usize::try_from(to) {
            doing.move_sound(&id, to);
        }
    });
    let doing = engine.clone();
    window.on_sound_group(move |id, group| doing.set_sound_group(&id, &group));
    let doing = engine.clone();
    window.on_sound_shown(move |id, shown| doing.set_sound_hidden(&id, !shown));
    let doing = engine.clone();
    window.on_sound_start(move |id, step| doing.change_sound_start(&id, step as i64));
    let doing = engine.clone();
    window.on_sound_length(move |id, step| doing.change_sound_length(&id, step as i64));
    let doing = engine.clone();
    window.on_sounds_both(move |both| doing.set_sounds_both(both));
    let doing = engine.clone();
    window.on_sounds_pads(move |pads| doing.set_sounds_pads(pads));
    let doing = engine.clone();
    window.on_sound_fade(move |id, fade| doing.set_sound_fade(&id, fade));
    let doing = engine.clone();
    window.on_sounds_duck(move |duck| doing.set_sounds_duck(duck));
    let doing = engine.clone();
    window.on_sounds_place(move |choice| doing.set_sounds_where(&choice));
    let doing = engine.clone();
    window.on_sounds_check_cable(move || doing.check_cable());
    let doing = engine.clone();
    window.on_sounds_cable_setup(move || doing.open_guide(CABLE_SITE.into()));
}
