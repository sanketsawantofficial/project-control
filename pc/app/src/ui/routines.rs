//! Routines (module 76): the page's words, and its buttons.

use super::*;

thread_local! {
    /// The routine being made or changed on the Routines page, and what's wrong with it.
    static ROUTINE: RefCell<Option<(crate::routine_editor::RoutineEditor, Vec<String>)>> =
        const { RefCell::new(None) };
}

/// The step list's words, "OBS · Change scene", and the action each one adds.
pub(super) fn step_choices() -> Vec<(String, &'static str)> {
    step_choices_for("")
}

/// The steps that match words typed in Find a step; all of them for none.
fn step_choices_for(words: &str) -> Vec<(String, &'static str)> {
    editor::step_library(words, "")
        .into_iter()
        .map(|kind| {
            (
                format!("{} · {}", editor::pack_name(kind.pack), kind.label),
                kind.id,
            )
        })
        .collect()
}

pub(super) fn routines_model(view: &View) -> RoutinesModel {
    use crate::routine_editor::{days_words, when_words, DAYS_WORDS, WHEN_WORDS};
    use deck_core::routines::When;
    let rows: Vec<RoutineRow> = view
        .settings
        .routines
        .iter()
        .map(|routine| RoutineRow {
            id: routine.id.as_str().into(),
            name: routine.name.as_str().into(),
            when: routine.when.words().into(),
            steps: match routine.steps.len() {
                1 => "1 step".into(),
                n => format!("{n} steps").into(),
            },
            on: routine.on,
            waiting: view.waiting.contains(&routine.id),
            pc_only: routine.runs_laptop_things(),
        })
        .collect();
    let runs: Vec<RunRow> = view
        .runs
        .iter()
        .map(|run| RunRow {
            time: chrono::DateTime::from_timestamp(run.at, 0)
                .map(|at| at.with_timezone(&Local).format("%H:%M").to_string())
                .unwrap_or_default()
                .into(),
            name: run.name.as_str().into(),
            why: run.why.as_str().into(),
            text: run.text.as_str().into(),
            ok: run.ok,
        })
        .collect();
    let draft = ROUTINE.with(|routine| match routine.borrow().as_ref() {
        None => RoutineDraft::default(),
        Some((editor, problems)) => {
            let draft = &editor.draft;
            let step = draft.steps.get(editor.step);
            let fields: Vec<FieldItem> = step
                .map(|action| {
                    words::fields(action, view)
                        .into_iter()
                        .map(|field| FieldItem {
                            name: field.name.as_str().into(),
                            label: field.label.as_str().into(),
                            kind: field.kind.into(),
                            value: field.value.as_str().into(),
                            choices: model(
                                field.choices.iter().map(|c| c.as_str().into()).collect(),
                            ),
                            required: field.required,
                            hint: field.hint.as_str().into(),
                            error: Default::default(),
                            ask: crate::editor::ask_for(&action.id, &field.name).into(),
                        })
                        .collect()
                })
                .unwrap_or_default();
            RoutineDraft {
                open: true,
                new: editor.new,
                name: draft.name.as_str().into(),
                when: when_words(&draft.when).into(),
                time: editor.time.as_str().into(),
                days: match &draft.when {
                    When::Time { days, .. } => days_words(days),
                    _ => DAYS_WORDS[0],
                }
                .into(),
                app: editor.app.as_str().into(),
                waits: draft.waits_while_live,
                steps: model(
                    draft
                        .steps
                        .iter()
                        .map(|step| {
                            // "Change scene: Gameplay": the action, and what it's set to
                            let label = action_type(&step.id).map(|k| k.label).unwrap_or("?");
                            match step.fields.iter().find(|(name, _)| name != "uuid") {
                                // A wait says its unit: "Wait: 30 s"
                                Some((name, value)) if name == "seconds" => {
                                    format!("{label}: {value} s").into()
                                }
                                Some((_, value)) => format!("{label}: {value}").into(),
                                None => label.into(),
                            }
                        })
                        .collect(),
                ),
                step: editor.step as i32,
                fields: model(fields),
                problems: model(problems.iter().map(|p| p.as_str().into()).collect()),
            }
        }
    });
    RoutinesModel {
        routines: model(rows),
        runs: model(runs),
        draft,
        whens: model(WHEN_WORDS.iter().map(|w| (*w).into()).collect()),
        days: model(DAYS_WORDS.iter().map(|w| (*w).into()).collect()),
    }
}

pub(super) fn show_routines(window: &AppWindow, view: &View) {
    let next = routines_model(view);
    window.set_routines(next);
}

pub(super) fn redraw_routines(window: &AppWindow) {
    LATEST.with(|latest| show_routines(window, &latest.borrow()));
}

/// Change the routine being edited, then draw the page again.
pub(super) fn edit_routine(
    window: &AppWindow,
    change: impl FnOnce(&mut crate::routine_editor::RoutineEditor) -> Result<(), String>,
) {
    ROUTINE.with(|routine| {
        if let Some((editor, problems)) = routine.borrow_mut().as_mut() {
            *problems = match change(editor) {
                Ok(()) => Vec::new(),
                Err(problem) => vec![problem],
            };
        }
    });
    redraw_routines(window);
}

/// Open the editor on a routine: closed first for a moment, so its boxes start fresh.
pub(super) fn open_routine(
    window: &AppWindow,
    engine: &Engine,
    editor: crate::routine_editor::RoutineEditor,
) {
    engine.fetch_names(); // OBS's scenes and sources, for the steps' lists
    ROUTINE.with(|routine| *routine.borrow_mut() = None);
    redraw_routines(window);
    let weak = window.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(0), move || {
        ROUTINE.with(|routine| *routine.borrow_mut() = Some((editor, Vec::new())));
        if let Some(window) = weak.upgrade() {
            redraw_routines(&window);
        }
    });
}

pub(super) fn connect_routines(window: &AppWindow, engine: &Engine) {
    use crate::routine_editor::RoutineEditor;
    window.set_routine_steps(model(
        step_choices()
            .into_iter()
            .map(|(words, _)| words.into())
            .collect(),
    ));
    let weak = window.as_weak();
    window.on_routine_find_steps(move |words| {
        if let Some(window) = weak.upgrade() {
            window.set_routine_steps(model(
                step_choices_for(words.trim())
                    .into_iter()
                    .map(|(words, _)| words.into())
                    .collect(),
            ));
        }
    });
    window.set_page_starters(model(
        crate::editor::PAGE_STARTERS
            .iter()
            .map(|w| (*w).into())
            .collect(),
    ));
    window.set_routine_starters(model(
        crate::routine_editor::STARTERS
            .iter()
            .map(|w| (*w).into())
            .collect(),
    ));
    let doing = engine.clone();
    window.on_routine_starter(move |i| {
        if let Some(routine) = usize::try_from(i)
            .ok()
            .and_then(crate::routine_editor::starter)
        {
            doing.change_settings(|s| s.routines.push(routine));
        }
    });
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_routine_new(move || {
        if let Some(window) = weak.upgrade() {
            open_routine(&window, &doing, RoutineEditor::new_routine());
        }
    });
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_routine_edit(move |id| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let found = LATEST.with(|latest| {
            latest
                .borrow()
                .settings
                .routines
                .iter()
                .find(|r| r.id == id.as_str())
                .cloned()
        });
        if let Some(routine) = found {
            open_routine(&window, &doing, RoutineEditor::edit(&routine));
        }
    });
    let doing = engine.clone();
    window.on_routine_try(move |id| {
        doing.run_routine(&id, crate::engine::routines_words::TRIED);
    });
    let doing = engine.clone();
    window.on_routine_turn(move |id, on| {
        change_setting(&doing, |s| {
            if let Some(routine) = s.routines.iter_mut().find(|r| r.id == id.as_str()) {
                routine.on = on;
            }
            Ok(())
        })
    });
    macro_rules! on_edit {
        ($setter:ident, |$editor:ident $(, $arg:ident)*| $body:expr) => {{
            let weak = window.as_weak();
            window.$setter(move |$($arg),*| {
                if let Some(window) = weak.upgrade() {
                    edit_routine(&window, |$editor| $body);
                }
            });
        }};
    }
    on_edit!(on_routine_name, |e, text| {
        e.set_name(&text);
        Ok(())
    });
    on_edit!(on_routine_when, |e, value| {
        e.set_when(&value);
        Ok(())
    });
    on_edit!(on_routine_time, |e, text| {
        e.set_time(&text);
        Ok(())
    });
    on_edit!(on_routine_days, |e, value| {
        e.set_days(&value);
        Ok(())
    });
    on_edit!(on_routine_app, |e, text| {
        e.set_app(&text);
        Ok(())
    });
    on_edit!(on_routine_waits, |e, on| {
        e.set_waits(on);
        Ok(())
    });
    on_edit!(on_routine_add_step, |e, words| {
        let id = step_choices()
            .into_iter()
            .find(|(choice, _)| choice.as_str() == words.as_str())
            .map(|(_, id)| id);
        match id {
            Some(id) => e.add_step(id),
            None => Ok(()),
        }
    });
    on_edit!(on_routine_pick_step, |e, index| {
        e.select_step(index.max(0) as usize);
        Ok(())
    });
    on_edit!(on_routine_move_step, |e, by| {
        e.move_step(by as isize);
        Ok(())
    });
    on_edit!(on_routine_move_step_to, |e, from, to| {
        if let (Ok(from), Ok(to)) = (usize::try_from(from), usize::try_from(to)) {
            e.move_step_to(from, to);
        }
        Ok(())
    });
    on_edit!(on_routine_remove_step, |e| {
        e.remove_step();
        Ok(())
    });
    connect_routine_editor(window, engine);
}

/// The routine being made: its boxes, saving, cancelling and removing it.
fn connect_routine_editor(window: &AppWindow, engine: &Engine) {
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_routine_field(move |name, value| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        if name == words::APP_PICK {
            let picked = LATEST.with(|latest| {
                let view = latest.borrow();
                let app = view.apps.iter().find(|app| app.name == value.as_str());
                app.map(|app| app.path.clone())
            });
            if let Some(path) = picked {
                let program = doing.program_of_shortcut(&path);
                edit_routine(&window, |editor| {
                    editor.set_step_app(&path, program.as_deref())
                });
            }
            return;
        }
        edit_routine(&window, |editor| editor.set_field(&name, &value));
    });
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_routine_browse(move |name| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        #[cfg(windows)]
        {
            let action = ROUTINE.with(|routine| {
                routine.borrow().as_ref().and_then(|(editor, _)| {
                    editor
                        .draft
                        .steps
                        .get(editor.step)
                        .map(|step| step.id.clone())
                })
            });
            let dialog = rfd::FileDialog::new();
            let picked = match action.as_deref() {
                Some("folder") => dialog.pick_folder(),
                Some("app") => dialog.add_filter("Programs", &["exe", "lnk"]).pick_file(),
                Some("sound") => dialog
                    .add_filter("Sounds", &["mp3", "wav", "ogg"])
                    .pick_file(),
                _ => dialog.pick_file(),
            };
            if let Some(path) = picked {
                let path = path.display().to_string();
                if action.as_deref() == Some("app") {
                    let program = doing.program_of_shortcut(&path);
                    edit_routine(&window, |editor| {
                        editor.set_step_app(&path, program.as_deref())
                    });
                } else {
                    edit_routine(&window, |editor| editor.set_field(&name, &path));
                }
            }
        }
        #[cfg(not(windows))]
        let _ = (&window, name, &doing);
    });
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_routine_save(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let checked =
            ROUTINE.with(|routine| routine.borrow().as_ref().map(|(editor, _)| editor.check()));
        match checked {
            None => {}
            Some(Err(problems)) => {
                ROUTINE.with(|routine| {
                    if let Some((_, shown)) = routine.borrow_mut().as_mut() {
                        *shown = problems;
                    }
                });
                redraw_routines(&window);
            }
            Some(Ok(saved)) => {
                let full = LATEST.with(|latest| {
                    let routines = &latest.borrow().settings.routines;
                    routines.len() >= deck_core::routines::MAX_ROUTINES
                        && !routines.iter().any(|r| r.id == saved.id)
                });
                if full {
                    doing.tell(
                        false,
                        format!(
                            "This PC keeps {} routines at most. Delete one first.",
                            deck_core::routines::MAX_ROUTINES
                        ),
                    );
                    return;
                }
                let name = saved.name.clone();
                change_setting(&doing, |s| {
                    match s.routines.iter_mut().find(|r| r.id == saved.id) {
                        Some(kept) => *kept = saved,
                        None => s.routines.push(saved),
                    }
                    Ok(())
                });
                ROUTINE.with(|routine| *routine.borrow_mut() = None);
                doing.tell(true, format!("{name} saved"));
                redraw_routines(&window);
            }
        }
    });
    let weak = window.as_weak();
    window.on_routine_cancel(move || {
        ROUTINE.with(|routine| *routine.borrow_mut() = None);
        if let Some(window) = weak.upgrade() {
            redraw_routines(&window);
        }
    });
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_routine_delete(move || {
        let id = ROUTINE.with(|routine| {
            routine
                .borrow_mut()
                .take()
                .filter(|(editor, _)| !editor.new)
                .map(|(editor, _)| editor.draft.id)
        });
        if let Some(id) = id {
            change_setting(&doing, |s| {
                s.routines.retain(|r| r.id != id);
                Ok(())
            });
        }
        if let Some(window) = weak.upgrade() {
            redraw_routines(&window);
        }
    });
}
