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
        if let Some(file) = rfd::FileDialog::new()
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
        if let Some(file) = rfd::FileDialog::new()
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
        if let Some(file) = rfd::FileDialog::new()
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
    window.on_add_incoming(move || {
        if let Some(incoming) = INCOMING.with(|shown| shown.borrow_mut().take()) {
            match doing.add_decks(incoming) {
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

pub(super) fn save_deck(window: &AppWindow, doing: &Engine, keep_editing: bool) {
    let checked = DESK.with(|desk| desk.borrow().editor.as_ref().map(Editor::check));
    match checked {
        Some(Ok(settings)) => match doing.save_settings(settings.clone()) {
            Ok(()) => DESK.with(|desk| {
                let mut desk = desk.borrow_mut();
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
        Some(Err(problems)) => DESK.with(|desk| desk.borrow_mut().problems = problems),
        None => {}
    }
    redraw_deck(window, true);
}
