//! The window: the engine's view drawn with the words of `words.rs`, and the window's
//! buttons wired to the engine. Nothing here decides anything; it only shows and asks.

use std::rc::Rc;

use chrono::Local;
use slint::{ModelRc, SharedString, VecModel};

use crate::engine::Engine;
use crate::view::View;
use crate::words::{self, CheckWords, HomeWords, SideWords};

slint::include_modules!();

fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::from(rows)))
}

fn checks(rows: &[CheckWords]) -> ModelRc<CheckRow> {
    model(
        rows.iter()
            .map(|row| CheckRow {
                label: row.label.as_str().into(),
                words: row.words.as_str().into(),
                ok: row.ok,
            })
            .collect(),
    )
}

fn side_model(side: &SideWords) -> Side {
    Side {
        chip: side.chip.as_str().into(),
        tone: side.tone.into(),
        obs: side.obs.as_str().into(),
        obs_ok: side.obs_ok,
        phones: side.phones.as_str().into(),
        phones_ok: side.phones_ok,
    }
}

fn home_model(home: &HomeWords) -> HomeModel {
    HomeModel {
        greeting: home.greeting.as_str().into(),
        headline: home.headline.as_str().into(),
        live: home.live,
        obs_connected: home.obs_connected,
        uses_obs: home.uses_obs,
        can_undo: home.can_undo,
        stats: model(
            home.stats
                .iter()
                .map(|stat| Stat {
                    label: stat.label.as_str().into(),
                    value: stat.value.as_str().into(),
                    sub: stat.sub.as_str().into(),
                    tone: stat.tone.into(),
                })
                .collect(),
        ),
        check_title: home.check_title.as_str().into(),
        check_summary: home.check_summary.as_str().into(),
        check_done: home.check_done,
        check_total: home.check_total,
        checks_left: checks(&home.checks_left),
        checks_right: checks(&home.checks_right),
        problems: checks(&home.problems),
        fix: home.fix.as_str().into(),
        fix_words: home.fix_words.as_str().into(),
        mic: home.mic.as_str().into(),
        mic_name: home.mic_name.as_str().into(),
        mic_guard: home.mic_guard,
        phones: model(
            home.phones
                .iter()
                .map(|phone| PhoneRow {
                    id: phone.id.as_str().into(),
                    name: phone.name.as_str().into(),
                    connected: phone.connected,
                    seen: phone.seen.as_str().into(),
                })
                .collect(),
        ),
        more_phones: home.more_phones.as_str().into(),
        decks: model(
            home.decks
                .iter()
                .map(|deck| DeckRow {
                    name: deck.name.as_str().into(),
                    detail: deck.detail.as_str().into(),
                    in_use: deck.in_use,
                })
                .collect(),
        ),
        log: model(
            home.log
                .iter()
                .map(|row| LogRow {
                    time: row.time.as_str().into(),
                    what: row.what.as_str().into(),
                    who: row.who.as_str().into(),
                    tone: row.tone.into(),
                })
                .collect(),
        ),
    }
}

/// The window, made once with what never changes.
pub fn window() -> Result<AppWindow, slint::PlatformError> {
    let window = AppWindow::new()?;
    window.set_app_name(deck_core::APP_NAME.into());
    window.set_version(deck_core::VERSION.into());
    window.set_website(SharedString::from(
        deck_core::WEBSITE.trim_start_matches("https://"),
    ));
    Ok(window)
}

/// Draw the view. Called on the window's own thread, each time the view changes.
pub fn show(window: &AppWindow, view: &View) {
    let now = Local::now();
    let home = words::home(view, now);
    window.set_side(side_model(&words::side(view)));
    if let Some(on_air) = home.stats.first() {
        window.set_clock(on_air.value.as_str().into());
    }
    window.set_home(home_model(&home));
    window.set_mode(words::mode(view).into());
    window.set_problem(view.problem.clone().unwrap_or_default().into());
    if let Some(toast) = &view.toast {
        if window.get_toast_serial() != toast.serial as i32 {
            window.set_toast_text(toast.text.as_str().into());
            window.set_toast_ok(toast.ok);
            window.set_toast_serial(toast.serial as i32);
        }
    }
}

/// Time on air ticks once a second while live, from OBS's own start time.
pub fn tick(window: &AppWindow, view: &View) {
    if view.state["live"] != true {
        return;
    }
    if let Some(since) = view.state["liveSince"].as_i64() {
        let shown = words::clock(Local::now().timestamp() - since);
        if window.get_clock() != shown.as_str() {
            window.set_clock(shown.into());
        }
    }
}

/// The window's buttons, each sent to the engine.
pub fn connect(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_panic(move || doing.panic());
    let doing = engine.clone();
    window.on_undo(move || doing.undo());
    let doing = engine.clone();
    window.on_go_live(move || doing.go_live(false));
    let doing = engine.clone();
    window.on_fix(move |what| doing.fix(&what));
    let doing = engine.clone();
    window.on_use_deck(move |name| doing.use_deck(&name));
}
