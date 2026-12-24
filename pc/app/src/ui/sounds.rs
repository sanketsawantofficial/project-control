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

/// Add one file, under a name of its own when one was asked for, and say how it went.
fn add_file(engine: &Engine, file: &std::path::Path, named: &str) {
    match engine.add_sound(file, named) {
        Ok(name) => engine.tell(true, format!("Added {name}")),
        Err(problem) => engine.tell(false, problem),
    }
}

/// Every file picked in one go: each is added, and one line says how many and what wasn't.
/// A name typed first goes to a single file only.
pub fn add_files(engine: &Engine, files: &[std::path::PathBuf], named: &str) {
    if let [file] = files {
        return add_file(engine, file, named);
    }
    let mut added = 0;
    let mut problems = Vec::new();
    for file in files {
        match engine.add_sound(file, "") {
            Ok(_) => added += 1,
            Err(problem) => problems.push(problem),
        }
    }
    let sounds = |n: usize| {
        if n == 1 {
            "1 sound".to_string()
        } else {
            format!("{n} sounds")
        }
    };
    match problems.first() {
        None if added == 0 => {}
        None => engine.tell(true, format!("Added {}", sounds(added))),
        Some(first) => engine.tell(
            false,
            format!("Added {} of {}. {first}", added, sounds(files.len())),
        ),
    }
}

/// A file dragged onto the window from its folder (plan 6.60): a sound goes on the board,
/// and the Sounds page shows it. Anything else is left alone, and says why.
pub fn file_dropped(window: &AppWindow, engine: &Engine, file: &std::path::Path) {
    let kind = file
        .extension()
        .map(|kind| kind.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if deck_core::sounds::KINDS.contains(&kind.as_str()) {
        window.set_page("sounds".into());
        add_file(engine, file, "");
    } else {
        engine.tell(false, "Only sound files (MP3, WAV) can be dropped here");
    }
}

/// Before a key press: when what had the keyboard is gone (a pop-up closed, or the button
/// pressed went away), the window takes it, so Ctrl+K, Ctrl+4 and Tab go on working.
pub fn keep_the_keyboard(window: &AppWindow) {
    let inner = i_slint_core::window::WindowInner::from_pub(window.window());
    let gone = inner.focus_item.borrow().upgrade().is_none();
    if gone {
        window.invoke_take_keyboard();
    }
}

/// Listen to Windows' own events: files dragged onto the window, and key presses. Only in
/// the running app: tests have no window of Windows' own.
pub fn listen_to_window(window: &AppWindow, engine: &Engine) {
    use slint::winit_030::winit::event::{ElementState, WindowEvent};
    use slint::winit_030::{EventResult, WinitWindowAccessor};
    let weak = window.as_weak();
    let doing = engine.clone();
    window.window().on_winit_window_event(move |_, event| {
        match (event, weak.upgrade()) {
            (WindowEvent::DroppedFile(file), Some(window)) => file_dropped(&window, &doing, file),
            (WindowEvent::KeyboardInput { event, .. }, Some(window))
                if event.state == ElementState::Pressed =>
            {
                keep_the_keyboard(&window);
            }
            _ => {}
        }
        EventResult::Propagate
    });
}

pub(super) fn connect_sounds(window: &AppWindow, engine: &Engine) {
    connect_bulk(window, engine);
    let doing = engine.clone();
    let weak = window.as_weak();
    window.on_sound_add(move |named| {
        // Windows' own file picker; the app never looks through folders by itself
        #[cfg(windows)]
        if let Some(files) = super::picker(&weak)
            .add_filter("Sounds", &deck_core::sounds::KINDS)
            .pick_files()
        {
            add_files(&doing, &files, &named);
        }
        #[cfg(not(windows))]
        let _ = (&doing, named, &weak);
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
