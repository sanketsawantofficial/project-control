//! After the stream: the page's words, and its buttons.

use super::*;

pub(super) fn show_after(window: &AppWindow, view: &View) {
    let chosen = window.get_after_chosen().max(0) as usize;
    let after = words::after(view, chosen, Local::now());
    let same = AFTER_SHOWN.with(|shown| shown.borrow().as_ref() == Some(&after));
    if same {
        return;
    }
    window.set_after(AfterModel {
        empty: after.empty,
        live: after.live,
        title: after.title.as_str().into(),
        chips: model(after.chips.iter().map(|c| c.as_str().into()).collect()),
        marks: model(
            after
                .marks
                .iter()
                .map(|m| MarkRow {
                    index: m.index as i32,
                    time: m.time.as_str().into(),
                    name: m.name.as_str().into(),
                    from: m.from.as_str().into(),
                })
                .collect(),
        ),
        groups: model(
            after
                .groups
                .iter()
                .map(|g| ChapterGroup {
                    title: g.title.as_str().into(),
                    vertical: g.vertical,
                    chapters: g.chapters.as_str().into(),
                    notes: model(g.notes.iter().map(|n| n.as_str().into()).collect()),
                    left_out: g.left_out.as_str().into(),
                    stretches: model(stretch_rows(&g.stretches)),
                })
                .collect(),
        ),
        clips: model(moment_rows(&after.clips)),
        catches: model(moment_rows(&after.catches)),
        streams: model(after.streams.iter().map(|s| s.as_str().into()).collect()),
        chosen: after.chosen as i32,
        make: model(
            after
                .make
                .iter()
                .map(|m| MakeRow {
                    label: m.label.as_str().into(),
                    why: m.why.as_str().into(),
                })
                .collect(),
        ),
        next_time: after.next_time.as_str().into(),
    });
    AFTER_SHOWN.with(|shown| *shown.borrow_mut() = Some(after));
}

pub(super) fn moment_rows(rows: &[words::MomentWords]) -> Vec<MomentRow> {
    rows.iter()
        .map(|m| MomentRow {
            time: m.time.as_str().into(),
            name: m.name.as_str().into(),
            file: m.file,
        })
        .collect()
}

pub(super) fn connect_after(window: &AppWindow, engine: &Engine) {
    let weak = window.as_weak();
    window.on_after_choose(move |_| {
        if let Some(window) = weak.upgrade() {
            LATEST.with(|latest| show_after(&window, &latest.borrow()));
        }
    });
    let doing = engine.clone();
    window.on_after_rename(move |index, name| {
        let started = AFTER_SHOWN.with(|shown| shown.borrow().as_ref().map(|a| a.started));
        if let Some(started) = started {
            if let Err(problem) = doing.rename_mark(started, index.max(0) as usize, &name) {
                doing.tell(false, problem);
            }
        }
    });
    let doing = engine.clone();
    window.on_after_copy(move |vertical| {
        let started = AFTER_SHOWN.with(|shown| shown.borrow().as_ref().map(|a| a.started));
        if let Some(started) = started {
            doing.copy_chapters(started, vertical);
        }
    });
    let doing = engine.clone();
    window.on_after_copy_scenes(move |vertical| {
        let started = AFTER_SHOWN.with(|shown| shown.borrow().as_ref().map(|a| a.started));
        if let Some(started) = started {
            doing.copy_scenes(started, vertical);
        }
    });
    let doing = engine.clone();
    window.on_after_leave_out(move |vertical, index, out| {
        let started = AFTER_SHOWN.with(|shown| shown.borrow().as_ref().map(|a| a.started));
        if let Some(started) = started {
            leave_out(&doing, started, vertical, index, out);
        }
    });
    // Home's Last stream card: the newest stream that has ended, as Home shows it
    let doing = engine.clone();
    window.on_home_leave_out(move |vertical, index, out| {
        let started = LATEST.with(|latest| {
            latest
                .borrow()
                .recaps
                .iter()
                .find(|recap| recap.length().is_some())
                .map(|recap| recap.started)
        });
        if let Some(started) = started {
            leave_out(&doing, started, vertical, index, out);
        }
    });
    let doing = engine.clone();
    window.on_after_make_key(move |index| {
        let made = AFTER_SHOWN.with(|shown| {
            shown
                .borrow()
                .as_ref()
                .and_then(|a| a.make.get(index.max(0) as usize).cloned())
        });
        if let Some(made) = made {
            doing.make_key(&made);
        }
    });
    let doing = engine.clone();
    window.on_after_next_time(move |note| doing.set_next_time(&note));
    let doing = engine.clone();
    window.on_after_show_clip(move |index| {
        let started = AFTER_SHOWN.with(|shown| shown.borrow().as_ref().map(|a| a.started));
        if let Some(started) = started {
            doing.show_clip(started, index.max(0) as usize);
        }
    });
}

/// A name under a stream's bar was pressed: leave its scene change out of the chapters,
/// or put it back, and say so in a line.
fn leave_out(engine: &Engine, started: i64, vertical: bool, index: i32, out: bool) {
    if index < 0 {
        return;
    }
    match engine.leave_out_scene(started, vertical, index as usize, out) {
        Ok(scene) if out => engine.tell(true, format!("{scene} is left out of the chapters")),
        Ok(scene) => engine.tell(true, format!("{scene} is back in the chapters")),
        Err(problem) => engine.tell(false, problem),
    }
}
