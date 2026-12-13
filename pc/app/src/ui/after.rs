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
        chapters: after.chapters.as_str().into(),
        notes: model(after.notes.iter().map(|n| n.as_str().into()).collect()),
        vertical: after.vertical,
        vertical_chapters: after.vertical_chapters.as_str().into(),
        scenes: after.scenes.as_str().into(),
        vertical_scenes: after.vertical_scenes.as_str().into(),
        vertical_notes: model(
            after
                .vertical_notes
                .iter()
                .map(|n| n.as_str().into())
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
