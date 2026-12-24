//! The Deck page's files: saving, sharing and opening decks, and Panic's steps.

use super::*;

/// Settings' decks in files and backups. Windows' own file pickers choose every file;
/// the app never looks through folders by itself.
pub(super) fn connect_deck_files(window: &AppWindow, engine: &Engine) {
    read_backups(engine);
    let doing = engine.clone();
    let weak_password = window.as_weak();
    window.on_save_decks(move |every| {
        let name = if every {
            "All decks.json".to_string()
        } else {
            let settings = LATEST.with(|latest| latest.borrow().settings.clone());
            let deck = settings
                .profiles
                .get(settings.active)
                .map(|deck| deck.name.clone())
                .unwrap_or_default();
            format!("{} deck.json", safe_file_name(&deck))
        };
        #[cfg(windows)]
        if let Some(file) = super::picker(&weak_password)
            .add_filter("Decks", &["json"])
            .set_file_name(&name)
            .save_file()
        {
            let password = weak_password
                .upgrade()
                .map(|w| w.get_file_password().to_string())
                .unwrap_or_default();
            match doing.export_decks(every, &file, &password) {
                Ok(words) => doing.tell(true, words),
                Err(problem) => doing.tell(false, problem),
            }
        }
        #[cfg(not(windows))]
        let _ = (&doing, name, &weak_password);
    });
    let doing = engine.clone();
    let weak = window.as_weak();
    window.on_save_logs(move || {
        #[cfg(windows)]
        if let Some(file) = super::picker(&weak)
            .add_filter("Logs", &["txt"])
            .set_file_name("App logs.txt")
            .save_file()
        {
            let password = weak
                .upgrade()
                .map(|w| w.get_file_password().to_string())
                .unwrap_or_default();
            match doing.save_logs(&file, &password) {
                Ok(words) => doing.tell(true, words),
                Err(problem) => doing.tell(false, problem),
            }
        }
        #[cfg(not(windows))]
        let _ = (&doing, &weak);
    });
    let doing = engine.clone();
    let weak = window.as_weak();
    window.on_open_decks(move || {
        #[cfg(windows)]
        if let Some(file) = super::picker(&weak)
            .add_filter(
                "Decks, or an Elgato profile",
                &["json", "streamDeckProfile"],
            )
            .pick_file()
        {
            let password = weak
                .upgrade()
                .map(|w| w.get_file_password().to_string())
                .unwrap_or_default();
            match doing.read_deck_file(&file, &password) {
                Ok(incoming) => {
                    INCOMING.with(|shown| *shown.borrow_mut() = Some(incoming));
                    if let Some(window) = weak.upgrade() {
                        redraw_settings(&window);
                    }
                }
                Err(problem) => doing.tell(false, problem),
            }
        }
        #[cfg(not(windows))]
        let _ = (&doing, &weak);
    });
    let doing = engine.clone();
    let weak = window.as_weak();
    window.on_add_incoming(move |turn_on| {
        if let Some(incoming) = INCOMING.with(|shown| shown.borrow_mut().take()) {
            match doing.add_decks(incoming, turn_on) {
                Ok(words) => doing.tell(true, words),
                Err(problem) => doing.tell(false, problem),
            }
        }
        if let Some(window) = weak.upgrade() {
            redraw_settings(&window);
        }
    });
    let weak = window.as_weak();
    window.on_drop_incoming(move || {
        INCOMING.with(|shown| *shown.borrow_mut() = None);
        if let Some(window) = weak.upgrade() {
            redraw_settings(&window);
        }
    });
    connect_backups(window, engine);
    connect_picture(window, engine);
}

/// Backups: made now, removed and put back.
fn connect_backups(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    let weak = window.as_weak();
    window.on_back_up_now(move || {
        match doing.back_up_now() {
            Ok(()) => doing.tell(true, "Backed up"),
            Err(problem) => doing.tell(false, problem),
        }
        read_backups(&doing);
        if let Some(window) = weak.upgrade() {
            redraw_settings(&window);
        }
    });
    let doing = engine.clone();
    let weak = window.as_weak();
    window.on_remove_backup(move |index| {
        let path = BACKUPS.with(|backups| {
            backups
                .borrow()
                .get(index as usize)
                .map(|backup| backup.path.clone())
        });
        if let Some(path) = path {
            match doing.remove_backup(&path) {
                Ok(()) => doing.tell(true, "Backup deleted"),
                Err(problem) => doing.tell(false, problem),
            }
        }
        read_backups(&doing);
        if let Some(window) = weak.upgrade() {
            redraw_settings(&window);
        }
    });
    let doing = engine.clone();
    let weak = window.as_weak();
    window.on_restore(move |index| {
        let path = BACKUPS.with(|backups| {
            backups
                .borrow()
                .get(index as usize)
                .map(|backup| backup.path.clone())
        });
        if let Some(path) = path {
            match doing.restore(&path) {
                Ok(()) => doing.tell(true, "Restored. Your decks before it are in Backups."),
                Err(problem) => doing.tell(false, problem),
            }
        }
        read_backups(&doing);
        if let Some(window) = weak.upgrade() {
            redraw_settings(&window);
        }
    });
}

/// A deck's name as a file name: characters Windows refuses become spaces.
pub(super) fn safe_file_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| {
            if "<>:\"/\\|?*".contains(c) || c.is_control() {
                ' '
            } else {
                c
            }
        })
        .collect();
    let clean = clean.trim();
    if clean.is_empty() {
        "My".to_string()
    } else {
        clean.to_string()
    }
}

/// The Deck screen's buttons: viewing, then the editor.
/// Save deck, from the page or from the key panel (`keep_editing`, plan 6.63): check,
/// save, send to the phones. From the page Edit deck ends; from the panel a fresh editor
/// opens on the saved deck at the same page, with the panel closed.
/// Was Panic step `index` run at once, in the batch Undo puts back (plan 6.62)?
pub(super) fn panic_at_once(settings: &deck_core::deck::Settings, index: usize) -> bool {
    settings
        .panic
        .get(index)
        .is_some_and(|step| deck_core::actions::panic_runs_at_once(&step.id))
}

/// Panic's added steps, numbered the way they run: after the fixed rows (safe scene, mic
/// and, when there is one, desktop sound), the ones at once, then the ones one by one.
pub(super) fn panic_list(
    settings: &deck_core::deck::Settings,
    watched: &[&str],
    desktop: bool,
) -> Vec<StepItem> {
    let steps = setup::other_panic_steps(settings, watched);
    let fixed = if desktop { 3 } else { 2 };
    let (at_once, after): (Vec<_>, Vec<_>) = steps
        .into_iter()
        .partition(|(index, _)| panic_at_once(settings, *index));
    let first_number = [fixed + 1, fixed + 1 + at_once.len()];
    let numbered = [at_once, after]
        .into_iter()
        .zip(first_number)
        .flat_map(|(group, start)| {
            let count = group.len();
            group
                .into_iter()
                .enumerate()
                .map(move |(place, (index, words))| (place, count, start, index, words))
        })
        .collect::<Vec<_>>();
    let shown: Vec<usize> = numbered.iter().map(|(_, _, _, index, _)| *index).collect();
    numbered
        .into_iter()
        .enumerate()
        .map(|(at, (place, count, start, index, words))| StepItem {
            index: index as i32,
            before: if place > 0 { shown[at - 1] as i32 } else { -1 },
            after: if place + 1 < count {
                shown[at + 1] as i32
            } else {
                -1
            },
            words: words.into(),
            at_once: panic_at_once(settings, index),
            number: (start + place) as i32,
            first: place == 0,
            last: place + 1 == count,
        })
        .collect()
}

/// Saves the decks as edited over the settings as they are now, and gives what was saved.
/// `before`: what the copy was opened with; None for the one open in Edit deck.
fn save_decks(
    engine: &Engine,
    before: Option<deck_core::deck::Settings>,
    edited: deck_core::deck::Settings,
) -> Result<deck_core::deck::Settings, String> {
    let now = engine.settings();
    let before = before
        .or_else(|| {
            DESK.with(|desk| {
                let desk = desk.borrow();
                desk.editor.as_ref().map(|editor| editor.before().clone())
            })
        })
        .unwrap_or_else(|| now.clone());
    let joined = crate::editor::over(&before, edited, now);
    engine.save_settings(joined.clone())?;
    Ok(joined)
}

pub(super) fn save_deck(window: &AppWindow, doing: &Engine, keep_editing: bool) {
    let live = LATEST.with(|latest| crate::words::live_any(&latest.borrow().state));
    let checked = DESK.with(|desk| {
        desk.borrow()
            .editor
            .as_ref()
            .map(|editor| (editor.check(), editor.deck == editor.settings().active))
    });
    match checked {
        // Live, and this is the deck on the phones: it waits for the stream to end (final
        // design, "While live, changes wait"), and Done still closes
        Some((Ok(settings), true)) if live => DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            if keep_editing {
                desk.waiting = true;
                if let Some(editor) = desk.editor.as_mut() {
                    editor.select(None);
                }
            } else if let Some(editor) = desk.editor.take() {
                desk.deck = editor.deck;
                desk.page = editor.page;
                desk.held = Some((editor.before().clone(), settings));
                desk.waiting = false;
            }
            desk.library_open = false;
            desk.problems.clear();
        }),
        Some((Ok(settings), _)) => match save_decks(doing, None, settings) {
            Ok(settings) => DESK.with(|desk| {
                let mut desk = desk.borrow_mut();
                desk.waiting = false;
                if let Some(editor) = desk.editor.take() {
                    desk.deck = editor.deck;
                    desk.page = editor.page;
                    desk.picked = editor.deck != editor.settings().active;
                    if keep_editing {
                        desk.editor = Some(editor.reopen(settings));
                    }
                }
                desk.library_open = false;
                desk.problems.clear();
            }),
            Err(problem) => DESK.with(|desk| desk.borrow_mut().problems = vec![problem]),
        },
        Some((Err(problems), _)) => DESK.with(|desk| desk.borrow_mut().problems = problems),
        None => {}
    }
    redraw_deck(window, true);
}

thread_local! {
    /// The engine, so a change in Edit deck saves itself (final design: no Save button).
    static SAVER: RefCell<Option<Engine>> = const { RefCell::new(None) };
    /// Counts changes, so only the last of a quick run of them saves.
    static SAVE_TURN: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// How long after the last change Edit deck saves: typing a name saves once, on a pause.
const SAVE_AFTER: std::time::Duration = std::time::Duration::from_millis(600);

/// Edit deck saves itself (final design, "It saves itself"): set up once with the engine.
pub(super) fn save_with(engine: &Engine) {
    SAVER.with(|saver| *saver.borrow_mut() = Some(engine.clone()));
}

/// A moment after the last change, the deck is checked and saved, and the phones follow.
/// Only when there is something to save: a change, or a deck held while live once the
/// stream has ended.
pub(super) fn save_soon(window: &AppWindow) {
    let live = LATEST.with(|latest| crate::words::live_any(&latest.borrow().state));
    let due = DESK.with(|desk| {
        let desk = desk.borrow();
        let changed = desk.editor.as_ref().is_some_and(|editor| {
            editor.changed()
                && desk
                    .failed
                    .as_ref()
                    .is_none_or(|failed| *failed != editor.settings().to_json())
        });
        (changed && !desk.waiting) || ((desk.waiting || desk.held.is_some()) && !live)
    });
    if !due {
        return;
    }
    let turn = SAVE_TURN.with(|t| {
        t.set(t.get() + 1);
        t.get()
    });
    let weak = window.as_weak();
    slint::Timer::single_shot(SAVE_AFTER, move || {
        if SAVE_TURN.with(std::cell::Cell::get) != turn {
            return;
        }
        if let Some(window) = weak.upgrade() {
            save_now(&window, false);
        }
    });
}

/// Saves the working copy now, unless it waits for the stream to end. `apply_now`: the
/// person picked Apply now, so a change to the deck in use goes to the phones while live.
pub(super) fn save_now(window: &AppWindow, apply_now: bool) {
    let Some(engine) = SAVER.with(|saver| saver.borrow().clone()) else {
        return;
    };
    let live = LATEST.with(|latest| crate::words::live_any(&latest.borrow().state));
    let ready = DESK.with(|desk| {
        let mut desk = desk.borrow_mut();
        let Some(editor) = desk.editor.as_ref() else {
            // Edit deck closed while live: its deck goes once the stream ends
            return match desk.held.take() {
                Some(held) if live && !apply_now => {
                    desk.held = Some(held);
                    None
                }
                held => held.map(|(before, settings)| (Some(before), settings)),
            };
        };
        if !editor.changed() {
            desk.waiting = false;
            return None;
        }
        let in_use = editor.deck == editor.settings().active;
        match editor.check() {
            Ok(_) if live && in_use && !apply_now => {
                desk.waiting = true;
                None
            }
            Ok(settings) => Some((None, settings)),
            // What's wrong shows above the keys; it saves once it's put right
            Err(problems) => {
                desk.failed = Some(editor.settings().to_json());
                desk.problems = problems;
                None
            }
        }
    });
    if let Some((held, settings)) = ready {
        let from_editor = held.is_none();
        match save_decks(&engine, held, settings.clone()) {
            Ok(_) => DESK.with(|desk| {
                let mut desk = desk.borrow_mut();
                desk.waiting = false;
                desk.failed = None;
                desk.problems.clear();
                if from_editor {
                    if let Some(editor) = desk.editor.as_mut() {
                        editor.mark_saved(settings);
                    }
                }
            }),
            Err(problem) => DESK.with(|desk| desk.borrow_mut().problems = vec![problem]),
        }
    }
    redraw_deck(window, false);
}

/// Share and add decks' picture for posting (final design): Windows' own picker chooses
/// where the PNG goes; nothing is posted for you.
fn connect_picture(window: &AppWindow, engine: &Engine) {
    let weak = window.as_weak();
    window.on_make_deck_picture(move || {
        if let Some(window) = weak.upgrade() {
            LATEST.with(|latest| fill_picture(&window, &latest.borrow()));
            window.set_picture_open(true);
        }
    });
    let doing = engine.clone();
    let weak = window.as_weak();
    window.on_save_deck_picture(move |x, y, w, h| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let png = match deck_picture_png(&window, (x, y, w, h)) {
            Ok(png) => png,
            Err(problem) => return doing.tell(false, problem),
        };
        #[cfg(windows)]
        if let Some(file) = super::picker(&weak)
            .add_filter("Picture", &["png"])
            .set_file_name(format!(
                "{} deck.png",
                safe_file_name(&window.get_picture_deck())
            ))
            .save_file()
        {
            match std::fs::write(&file, &png) {
                Ok(()) => {
                    window.set_picture_open(false);
                    doing.tell(true, "Saved the picture of your deck");
                }
                Err(error) => doing.tell(false, format!("Couldn't save the picture: {error}")),
            }
        }
        #[cfg(not(windows))]
        let _ = (&doing, png);
    });
}

/// The deck's picture, cut from the window as it shows now: `(x, y, w, h)` in the
/// window's own units, as a PNG.
pub fn deck_picture_png(
    window: &AppWindow,
    (x, y, w, h): (f32, f32, f32, f32),
) -> Result<Vec<u8>, String> {
    let shot = window
        .window()
        .take_snapshot()
        .map_err(|error| format!("The picture couldn't be made: {error}"))?;
    let scale = window.window().scale_factor();
    let px = |v: f32| (v * scale).round().max(0.0) as u32;
    deck_core::pictures::cut_png(
        shot.as_bytes(),
        shot.width(),
        shot.height(),
        (px(x), px(y), px(w), px(h)),
    )
}

/// The picture's deck: the deck in use, its first page's keys as the deck draws them.
pub(super) fn fill_picture(window: &AppWindow, view: &View) {
    let profile = view.settings.profile();
    let page = profile.pages.first();
    let keys: Vec<deck_core::deck::Key> = page.map(|page| page.keys.clone()).unwrap_or_default();
    window.set_picture_deck(profile.name.as_str().into());
    window.set_picture_page(
        page.map(|page| page.name.as_str())
            .unwrap_or_default()
            .into(),
    );
    window.set_picture_keys(model(super::deck::key_tiles(&keys, view)));
}
