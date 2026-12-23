//! Routines (module 76): the page's words, and its buttons.

use super::*;
use crate::routine_editor::RoutineEditor;

/// The routine being made or changed on the Routines page. It saves itself (final design,
/// "It saves itself"), so there is no Save button: Undo steps back instead.
struct Open {
    editor: RoutineEditor,
    /// What the last change got wrong, like a field that can't take what was typed.
    problems: Vec<String>,
    /// The routine before each change, newest last, and what the last change was: a name
    /// typed letter by letter is one step back.
    history: Vec<RoutineEditor>,
    last: &'static str,
}

/// How many changes Undo can step back through.
const UNDO_STEPS: usize = 50;

/// How long after the last change it saves: typing a name saves once, on a pause.
const SAVE_AFTER: std::time::Duration = std::time::Duration::from_millis(600);

thread_local! {
    static ROUTINE: RefCell<Option<Open>> = const { RefCell::new(None) };
    /// Counts changes, so only the last of a quick run of them saves.
    static SAVE_TURN: Cell<u64> = const { Cell::new(0) };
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
            picked: is_picked(&routine.id),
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
            time: deck_core::times::at(run.at).into(),
            name: run.name.as_str().into(),
            why: run.why.as_str().into(),
            text: run.text.as_str().into(),
            ok: run.ok,
        })
        .collect();
    let draft = ROUTINE.with(|routine| match routine.borrow().as_ref() {
        None => RoutineDraft::default(),
        Some(Open {
            editor,
            problems,
            history,
            ..
        }) => {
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
                minutes: editor.minutes.as_str().into(),
                scene: editor.scene.as_str().into(),
                scenes: model({
                    // A scene OBS doesn't list (renamed, or OBS closed) stays offered
                    let mut scenes = view.names.scenes.clone();
                    if !editor.scene.is_empty() && !scenes.contains(&editor.scene) {
                        scenes.insert(0, editor.scene.clone());
                    }
                    scenes.iter().map(|s| s.as_str().into()).collect()
                }),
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
                can_undo: !history.is_empty(),
                // Said quietly while it can't save yet: a new routine starts with no step
                missing: match editor.check() {
                    Ok(_) => SharedString::new(),
                    Err(missing) => missing.join(". ").into(),
                },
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
    let mut next = routines_model(view);
    let now = window.get_routines();
    same_lists!(now, next: routines, runs, whens, days);
    window.set_routines(next);
}

pub(super) fn redraw_routines(window: &AppWindow) {
    LATEST.with(|latest| show_routines(window, &latest.borrow()));
}

/// Change the routine being edited, draw the page again, and save it a moment later.
/// `what` names the kind of change: a run of the same typed one is a single step back.
fn edit_routine(
    window: &AppWindow,
    engine: &Engine,
    what: &'static str,
    change: impl FnOnce(&mut RoutineEditor) -> Result<(), String>,
) {
    ROUTINE.with(|routine| {
        if let Some(open) = routine.borrow_mut().as_mut() {
            let before = open.editor.clone();
            open.problems = change(&mut open.editor).err().into_iter().collect();
            let changed = before.draft != open.editor.draft
                || before.time != open.editor.time
                || before.app != open.editor.app
                || before.minutes != open.editor.minutes;
            let typed = matches!(what, "name" | "time" | "app" | "minutes" | "field");
            if changed && !(typed && open.last == what) {
                open.history.push(before);
                if open.history.len() > UNDO_STEPS {
                    open.history.remove(0);
                }
            }
            if changed {
                open.last = what;
            }
        }
    });
    redraw_routines(window);
    save_soon(engine);
}

/// Save the routine open, once nothing has changed for a moment.
fn save_soon(engine: &Engine) {
    let turn = SAVE_TURN.with(|t| {
        t.set(t.get() + 1);
        t.get()
    });
    let doing = engine.clone();
    slint::Timer::single_shot(SAVE_AFTER, move || {
        if SAVE_TURN.with(Cell::get) == turn {
            let _ = save_now(&doing);
        }
    });
}

/// Save the routine open when it is whole; what is missing otherwise. The one kept before
/// stays as it was until then.
fn save_now(engine: &Engine) -> Result<(), String> {
    let checked = ROUTINE.with(|routine| routine.borrow().as_ref().map(|open| open.editor.check()));
    let saved = match checked {
        None => return Ok(()),
        Some(Err(missing)) => return Err(missing.join(". ")),
        Some(Ok(saved)) => saved,
    };
    let kept = LATEST.with(|latest| latest.borrow().settings.routines.clone());
    match kept.iter().find(|routine| routine.id == saved.id) {
        Some(same) if *same == saved => return Ok(()),
        Some(_) => {}
        None if kept.len() >= deck_core::routines::MAX_ROUTINES => {
            return Err(format!(
                "This PC keeps {} routines at most. Remove one first",
                deck_core::routines::MAX_ROUTINES
            ));
        }
        None => {}
    }
    change_setting(engine, |s| {
        match s.routines.iter_mut().find(|r| r.id == saved.id) {
            // Its switch is in the list, not in the editor
            Some(kept) => {
                *kept = deck_core::routines::Routine {
                    on: kept.on,
                    ..saved
                }
            }
            None => s.routines.push(saved),
        }
        Ok(())
    });
    ROUTINE.with(|routine| {
        if let Some(open) = routine.borrow_mut().as_mut() {
            open.editor.new = false;
        }
    });
    Ok(())
}

/// Open the editor on a routine: closed first for a moment, so its boxes start fresh.
pub(super) fn open_routine(window: &AppWindow, engine: &Engine, editor: RoutineEditor) {
    engine.fetch_names(); // OBS's scenes and sources, for the steps' lists
                          // The one open before keeps its last change
    let _ = save_now(engine);
    ROUTINE.with(|routine| *routine.borrow_mut() = None);
    // Find a step starts empty, so its list is whole again: words typed the last time
    // left it empty until the app was opened again (beta.10's hand test)
    window.invoke_routine_find_steps(SharedString::new());
    redraw_routines(window);
    let weak = window.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(0), move || {
        ROUTINE.with(|routine| {
            *routine.borrow_mut() = Some(Open {
                editor,
                problems: Vec::new(),
                history: Vec::new(),
                last: "",
            })
        });
        if let Some(window) = weak.upgrade() {
            redraw_routines(&window);
        }
    });
}

/// The ready-made sets: a page's keys, and the routines an empty Routines page offers.
fn connect_starters(window: &AppWindow, engine: &Engine) {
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
        let scenes = LATEST.with(|latest| latest.borrow().names.scenes.clone());
        if let Some(routine) = usize::try_from(i)
            .ok()
            .and_then(|index| crate::routine_editor::starter(index, &scenes))
        {
            doing.change_settings(|s| s.routines.push(routine));
        }
    });
}

pub(super) fn connect_routines(window: &AppWindow, engine: &Engine) {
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
    connect_starters(window, engine);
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
        ($setter:ident, $what:literal, |$editor:ident $(, $arg:ident)*| $body:expr) => {{
            let weak = window.as_weak();
            let doing = engine.clone();
            window.$setter(move |$($arg),*| {
                if let Some(window) = weak.upgrade() {
                    edit_routine(&window, &doing, $what, |$editor| $body);
                }
            });
        }};
    }
    on_edit!(on_routine_name, "name", |e, text| {
        e.set_name(&text);
        Ok(())
    });
    on_edit!(on_routine_when, "when", |e, value| {
        e.set_when(&value);
        Ok(())
    });
    on_edit!(on_routine_time, "time", |e, text| {
        e.set_time(&text);
        Ok(())
    });
    on_edit!(on_routine_days, "days", |e, value| {
        e.set_days(&value);
        Ok(())
    });
    on_edit!(on_routine_app, "app", |e, text| {
        e.set_app(&text);
        Ok(())
    });
    on_edit!(on_routine_minutes, "minutes", |e, text| {
        e.set_minutes(&text);
        Ok(())
    });
    on_edit!(on_routine_scene, "scene", |e, value| {
        e.set_scene(&value);
        Ok(())
    });
    on_edit!(on_routine_waits, "waits", |e, on| {
        e.set_waits(on);
        Ok(())
    });
    on_edit!(on_routine_add_step, "steps", |e, words| {
        let id = step_choices()
            .into_iter()
            .find(|(choice, _)| choice.as_str() == words.as_str())
            .map(|(_, id)| id);
        match id {
            Some(id) => e.add_step(id),
            None => Ok(()),
        }
    });
    on_edit!(on_routine_pick_step, "pick", |e, index| {
        e.select_step(index.max(0) as usize);
        Ok(())
    });
    on_edit!(on_routine_move_step, "steps", |e, by| {
        e.move_step(by as isize);
        Ok(())
    });
    on_edit!(on_routine_move_step_to, "steps", |e, from, to| {
        if let (Ok(from), Ok(to)) = (usize::try_from(from), usize::try_from(to)) {
            e.move_step_to(from, to);
        }
        Ok(())
    });
    on_edit!(on_routine_remove_step, "steps", |e| {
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
                edit_routine(&window, &doing, "app step", |editor| {
                    editor.set_step_app(&path, program.as_deref())
                });
            }
            return;
        }
        edit_routine(&window, &doing, "field", |editor| {
            editor.set_field(&name, &value)
        });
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
                routine.borrow().as_ref().and_then(|open| {
                    open.editor
                        .draft
                        .steps
                        .get(open.editor.step)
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
                    edit_routine(&window, &doing, "app step", |editor| {
                        editor.set_step_app(&path, program.as_deref())
                    });
                } else {
                    edit_routine(&window, &doing, "file", |editor| {
                        editor.set_field(&name, &path)
                    });
                }
            }
        }
        #[cfg(not(windows))]
        let _ = (&window, name, &doing);
    });
    // Done: closes the editor. Everything whole is saved already; what isn't is said
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_routine_done(move || {
        let left = save_now(&doing).err();
        let new = ROUTINE.with(|routine| routine.borrow_mut().take().map(|open| open.editor));
        if let (Some(missing), Some(editor)) = (left, new) {
            // A new routine with no steps was only looked at: nothing to say
            if !(editor.new && editor.draft.steps.is_empty()) {
                let kept = if editor.new {
                    "Not saved"
                } else {
                    "Kept as it was"
                };
                doing.tell(false, format!("{kept}: {missing}"));
            }
        }
        if let Some(window) = weak.upgrade() {
            redraw_routines(&window);
        }
    });
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_routine_undo(move || {
        ROUTINE.with(|routine| {
            if let Some(open) = routine.borrow_mut().as_mut() {
                if let Some(before) = open.history.pop() {
                    let new = open.editor.new;
                    open.editor = RoutineEditor { new, ..before };
                    open.problems.clear();
                    open.last = "";
                }
            }
        });
        if let Some(window) = weak.upgrade() {
            redraw_routines(&window);
        }
        save_soon(&doing);
    });
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_routine_delete(move || {
        let id = ROUTINE.with(|routine| {
            routine
                .borrow_mut()
                .take()
                .filter(|open| !open.editor.new)
                .map(|open| open.editor.draft.id)
        });
        if let Some(window) = weak.upgrade() {
            if let Some(id) = id {
                remove_routines(&window, &doing, &[id]);
            }
            redraw_routines(&window);
        }
    });
}
