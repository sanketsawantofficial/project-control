//! Several things at once (plan 6.59) on Sounds, Routines and Phones, and Undo for what
//! they remove: pick with Select or Ctrl+click, then one bar changes them together.

use super::*;
use std::collections::BTreeSet;

/// What Undo does after a removal.
type PutBack = Box<dyn FnOnce(&Engine)>;

thread_local! {
    /// The ids picked on the page open now.
    static PICKED: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
    /// The last removal, until its Undo bar goes.
    static UNDO: RefCell<Option<PutBack>> = const { RefCell::new(None) };
}

pub(super) fn is_picked(id: &str) -> bool {
    PICKED.with(|picked| picked.borrow().contains(id))
}

/// Every id the page shows, in its order.
fn ids(page: &str) -> Vec<String> {
    LATEST.with(|latest| {
        let view = latest.borrow();
        match page {
            "sounds" => view.sounds.iter().map(|s| s.id.clone()).collect(),
            "routines" => view
                .settings
                .routines
                .iter()
                .map(|r| r.id.clone())
                .collect(),
            "phones" => view.phones.iter().map(|p| p.id.clone()).collect(),
            _ => Vec::new(),
        }
    })
}

/// Draw the page again with its ticks, and how many there are.
fn show_picked(window: &AppWindow) {
    window.set_picked_count(PICKED.with(|picked| picked.borrow().len() as i32));
    LATEST.with(|latest| {
        let view = latest.borrow();
        match window.get_page().as_str() {
            "sounds" => {
                // In place, so an open card or a name being typed stays
                let mut sounds = sounds_model(&view);
                sounds.rows = refresh(window.get_sounds().rows, sounds.rows.iter().collect());
                window.set_sounds(sounds);
            }
            "routines" => show_routines(window, &view),
            "phones" => show_phones(window, &view),
            _ => {}
        }
    });
}

/// "Horn removed", or "3 sounds removed".
pub fn removed_words(names: &[String], many: &str) -> String {
    match names {
        [one] => format!("{one} removed"),
        _ => format!("{} {many} removed", names.len()),
    }
}

/// Say what went, with Undo for 10 seconds.
fn offer_undo(window: &AppWindow, words: String, put_back: PutBack) {
    UNDO.with(|undo| *undo.borrow_mut() = Some(put_back));
    window.set_undo_bulk(true);
    window.set_undo_note(words.into());
    window.set_undo_serial(window.get_undo_serial().wrapping_add(1));
}

/// Remove sounds, with Undo: their files wait until the bar has gone.
pub(super) fn remove_sounds(window: &AppWindow, engine: &Engine, ids: &[String]) {
    match engine.take_sounds(ids) {
        Ok(taken) => {
            let names: Vec<String> = taken.iter().map(|(_, s)| s.name.clone()).collect();
            offer_undo(
                window,
                removed_words(&names, "sounds"),
                Box::new(move |engine| engine.put_sounds_back(taken)),
            );
        }
        Err(problem) => engine.tell(false, problem),
    }
}

/// Remove routines, with Undo: each comes back in its place, on or off as it was.
pub(super) fn remove_routines(window: &AppWindow, engine: &Engine, ids: &[String]) {
    let gone: Vec<(usize, deck_core::routines::Routine)> = LATEST.with(|latest| {
        latest
            .borrow()
            .settings
            .routines
            .iter()
            .enumerate()
            .filter(|(_, routine)| ids.contains(&routine.id))
            .map(|(at, routine)| (at, routine.clone()))
            .collect()
    });
    if gone.is_empty() {
        return;
    }
    let removing = ids.to_vec();
    engine.change_settings(move |s| s.routines.retain(|r| !removing.contains(&r.id)));
    let names: Vec<String> = gone.iter().map(|(_, r)| r.name.clone()).collect();
    offer_undo(
        window,
        removed_words(&names, "routines"),
        Box::new(move |engine| {
            engine.change_settings(move |s| {
                for (at, routine) in gone {
                    if !s.routines.iter().any(|r| r.id == routine.id) {
                        let at = at.min(s.routines.len());
                        s.routines.insert(at, routine);
                    }
                }
            });
        }),
    );
}

/// The bar's work on everything picked. `what`: "remove", "on", "off", "louder", "quieter",
/// "hide", "show", or "group:Memes".
fn change_picked(window: &AppWindow, engine: &Engine, page: &str, what: &str) {
    let chosen: Vec<String> = ids(page).into_iter().filter(|id| is_picked(id)).collect();
    if chosen.is_empty() {
        return;
    }
    match (page, what) {
        ("sounds", "remove") => remove_sounds(window, engine, &chosen),
        ("sounds", "louder" | "quieter") => {
            let step = if what == "louder" { 10 } else { -10 };
            for id in &chosen {
                engine.change_sound_volume(id, step);
            }
        }
        ("sounds", "hide" | "show") => {
            for id in &chosen {
                engine.set_sound_hidden(id, what == "hide");
            }
        }
        ("sounds", _) => {
            if let Some(group) = what.strip_prefix("group:") {
                for id in &chosen {
                    engine.set_sound_group(id, group);
                }
            }
        }
        ("routines", "remove") => remove_routines(window, engine, &chosen),
        ("routines", "on" | "off") => {
            let on = what == "on";
            engine.change_settings(move |s| {
                for routine in s.routines.iter_mut().filter(|r| chosen.contains(&r.id)) {
                    routine.on = on;
                }
            });
        }
        // The page asked first: a removed phone has to be paired again
        ("phones", "remove") => {
            for id in &chosen {
                engine.forget_phone(id);
            }
        }
        _ => return,
    }
    if what == "remove" {
        PICKED.with(|picked| picked.borrow_mut().clear());
        window.set_picking(false);
    }
}

pub(super) fn connect_bulk(window: &AppWindow, engine: &Engine) {
    let weak = window.as_weak();
    window.on_pick_one(move |id| {
        PICKED.with(|picked| {
            let mut picked = picked.borrow_mut();
            if !picked.remove(id.as_str()) {
                picked.insert(id.to_string());
            }
        });
        if let Some(window) = weak.upgrade() {
            window.set_picking(true);
            show_picked(&window);
        }
    });
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_picked_do(move |what| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let page = window.get_page().to_string();
        match what.as_str() {
            "all" => PICKED.with(|picked| *picked.borrow_mut() = ids(&page).into_iter().collect()),
            "none" => {
                PICKED.with(|picked| picked.borrow_mut().clear());
                window.set_picking(false);
            }
            what => change_picked(&window, &doing, &page, what),
        }
        show_picked(&window);
    });
    let doing = engine.clone();
    window.on_undo_bulk_now(move || {
        if let Some(put_back) = UNDO.with(|undo| undo.borrow_mut().take()) {
            put_back(&doing);
        }
    });
    let doing = engine.clone();
    window.on_undo_gone(move || {
        // Undone already, or never undone: only the second leaves something to clear
        if UNDO.with(|undo| undo.borrow_mut().take()).is_some() {
            doing.clear_taken_sounds();
        }
    });
}
