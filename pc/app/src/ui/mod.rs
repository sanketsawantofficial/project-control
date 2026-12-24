//! The window: the engine's view drawn with the words of `words.rs`, and the window's
//! buttons wired to the engine. Nothing here decides anything; it only shows and asks.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use chrono::Local;
use qrcodegen::{QrCode, QrCodeEcc};
use slint::{
    ComponentHandle, Image, Model, ModelRc, Rgb8Pixel, SharedPixelBuffer, SharedString, VecModel,
};

use deck_core::actions::{action_type, PACKS};
use deck_core::deck::Tab;

use crate::editor::{self, Editor};
use crate::engine::Engine;
use crate::setup;
use crate::view::View;
use crate::words::{self, CheckWords, HomeWords, SideWords};

slint::include_modules!();

/// These lists of a page's new model, put into the lists already on screen (see [`refresh`]).
macro_rules! same_lists {
    ($now:ident, $next:ident: $($list:ident),+ $(,)?) => {
        $($next.$list = refresh($now.$list.clone(), $next.$list.iter().collect());)+
    };
}

mod after;
mod bulk;
mod deck;
mod deck_files;
pub use deck_files::deck_picture_png;
pub use sounds::{add_files, keep_the_keyboard, listen_to_window};
mod giveaway;
mod home_widgets;
mod modes;
mod routines;
mod settings;
mod sounds;

use after::*;
use bulk::*;
pub(crate) use deck::colour;
use deck::*;
use deck_files::*;
use giveaway::*;
use routines::*;
use settings::*;
use sounds::*;

/// A button's work on the window, while the window is still open.
fn on(window: &AppWindow, work: fn(&AppWindow)) -> impl Fn() + 'static {
    let weak = window.as_weak();
    move || {
        if let Some(window) = weak.upgrade() {
            work(&window);
        }
    }
}

fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::from(rows)))
}

/// The same list with new values, changed in place while it keeps its length: the rows
/// on screen stay and keep what they hold (an open card, a name being typed). A new list
/// only when rows come or go (plan 6.76: a phone's settings folded shut every few seconds).
fn refresh<T: Clone + PartialEq + 'static>(current: ModelRc<T>, rows: Vec<T>) -> ModelRc<T> {
    if let Some(list) = current.as_any().downcast_ref::<VecModel<T>>() {
        if list.row_count() == rows.len() {
            for (index, row) in rows.into_iter().enumerate() {
                if list.row_data(index).as_ref() != Some(&row) {
                    list.set_row_data(index, row);
                }
            }
            return current;
        }
    }
    model(rows)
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
        mic: side.mic.into(),
        mic_tone: side.mic_tone.into(),
        last: side.last.as_str().into(),
        last_tone: side.last_tone.into(),
        phones: side.phones.as_str().into(),
        phones_ok: side.phones_ok,
        phones_online: side.phones_online as i32,
        mode: side.mode.as_str().into(),
    }
}

fn stat_model(stat: &words::StatWords) -> Stat {
    Stat {
        label: stat.label.as_str().into(),
        value: stat.value.as_str().into(),
        sub: stat.sub.as_str().into(),
        tone: stat.tone.into(),
    }
}

/// The figures that need a look, as they are now.
fn show_needs_look(window: &AppWindow, stats: &[words::StatWords]) {
    let shown = words::needs_look(stats).into_iter().map(stat_model);
    window.set_needs_look(refresh(window.get_needs_look(), shown.collect()));
}

fn home_model(home: &HomeWords) -> HomeModel {
    HomeModel {
        // Set from the view in show_home: not part of Home's words
        update: Default::default(),
        crashed: false,
        level: 0.0,
        level_shown: false,
        hears: false,
        greeting: home.greeting.as_str().into(),
        season: home.season.as_str().into(),
        headline: home.headline.as_str().into(),
        live: home.live,
        obs_connected: home.obs_connected,
        uses_obs: home.uses_obs,
        can_undo: home.can_undo,
        stats: model(home.stats.iter().map(stat_model).collect()),
        rings: model(
            home.rings
                .iter()
                .map(|ring| HealthRing {
                    label: ring.label.as_str().into(),
                    value: ring.value.as_str().into(),
                    part: f32::from(ring.part) / 100.0,
                    kind: ring.kind.into(),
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
                    low: phone.low,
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
        last_stream: home.last_stream.as_str().into(),
        last_when: home.last_when.as_str().into(),
        stretches: model(stretch_rows(&home.stretches)),
        vertical_stretches: model(stretch_rows(&home.vertical_stretches)),
        stretch_label: home.stretch_label.as_str().into(),
        stretch_vertical: home.stretch_vertical,
        ticks: model(
            home.ticks
                .iter()
                .map(|tick| TickRow {
                    at: tick.at as f32 / 1000.0,
                    kind: tick.kind.as_str().into(),
                })
                .collect(),
        ),
        last_counts: model(home.last_counts.iter().map(|c| c.as_str().into()).collect()),
    }
}

/// The QR code a phone pairs with: one pixel per module, a quiet edge of four, dark on
/// white (cameras read that best). The window draws it large with sharp edges.
/// What the question before ending the stream runs; anything else is a key's id.
const END_STREAM: &str = "end-stream";

fn ask_first(window: &AppWindow, what: &str, title: &str, note: &str, yes: &str) {
    window.set_sure_title(title.into());
    window.set_sure_note(note.into());
    window.set_sure_yes(yes.into());
    window.set_sure_for(what.into());
}

/// The question's two askers and its yes.
fn connect_sure(window: &AppWindow, engine: &Engine) {
    let weak = window.as_weak();
    window.on_end_live(move || {
        if let Some(window) = weak.upgrade() {
            ask_first(
                &window,
                END_STREAM,
                "End the stream?",
                "Viewers see it end at once.",
                "End stream",
            );
        }
    });
    let doing = engine.clone();
    window.on_sure(move |what| {
        if what == END_STREAM {
            doing.end_stream();
        } else {
            doing.press(&what);
        }
    });
}

/// Run a key clicked in the window. One that a phone holds (End stream, Shut down) asks
/// first: here a click or Enter is all it takes, and a slip must never end a show.
fn press_or_ask(window: &AppWindow, engine: &Engine, id: &str) {
    let settings = engine.settings();
    let Some(key) = settings.key(id).filter(|key| key.holds()) else {
        engine.press(id);
        return;
    };
    let name = key.label.trim();
    let name = name.strip_suffix("(hold)").unwrap_or(name).trim_end();
    let title = if name.is_empty() {
        "Run this key?".to_string()
    } else {
        format!("{name}?")
    };
    let note = "On a phone you hold this key, so a slip can't run it.";
    ask_first(window, id, &title, note, "Run it");
}

pub fn qr_image(link: &str) -> Image {
    let Ok(code) = QrCode::encode_text(link, QrCodeEcc::Medium) else {
        return Image::default();
    };
    const EDGE: i32 = 4;
    let size = (code.size() + EDGE * 2) as u32;
    let mut pixels = SharedPixelBuffer::<Rgb8Pixel>::new(size, size);
    for (index, pixel) in pixels.make_mut_slice().iter_mut().enumerate() {
        let x = (index as u32 % size) as i32 - EDGE;
        let y = (index as u32 / size) as i32 - EDGE;
        *pixel = if code.get_module(x, y) {
            Rgb8Pixel::new(0x0A, 0x09, 0x12)
        } else {
            Rgb8Pixel::new(0xFF, 0xFF, 0xFF)
        };
    }
    Image::from_rgb8(pixels)
}

thread_local! {
    /// Stats: the tab picked by hand since the page opened; `None` follows what you're
    /// doing now (the design: "Opens on what you're doing now").
    static STATS_TAB: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
    /// The QR code shown now, made again only when its link changes.
    static QR: RefCell<(String, Image)> = RefCell::new((String::new(), Image::default()));
}

fn qr_for(link: &str) -> Image {
    QR.with(|cached| {
        let mut cached = cached.borrow_mut();
        if cached.0 != link {
            *cached = (link.to_string(), qr_image(link));
        }
        cached.1.clone()
    })
}

/// Where the Deck screen is: the deck and page shown, and the editor's working copy
/// while editing. It lives on the window's thread.
#[derive(Default)]
struct Desk {
    /// OBS's scenes as last seen, for "Add OBS's scenes" (plan 6.71).
    obs_scenes: Vec<String>,
    deck: usize,
    page: usize,
    editor: Option<Editor>,
    library_open: bool,
    adding: bool,
    /// The library picks a step to add, not a key.
    adding_step: bool,
    /// Find a key's results.
    found: Vec<editor::Spot>,
    query: String,
    group: String,
    /// The icon picker's group; empty until picked, then it opens on the key's own.
    icon_group: String,
    problems: Vec<String>,
    /// A box that refused what was typed (plan 6.65): the key's id, the field's name and
    /// what is wrong, said under that box instead of at the top of the page.
    field_error: Option<(String, String, String)>,
    /// The deck shown follows the one on the phones until the person picks another.
    picked: bool,
    /// OBS's names the editor's fields last offered.
    names: crate::view::ObsNames,
    /// Sounds or Chat shown in the keys' place: "", "sounds" or "chat".
    extra: &'static str,
    /// While live, a change to the deck in use waits until the stream ends (final design),
    /// unless the person picks Apply now.
    waiting: bool,
    /// The decks as Edit deck left them while live, saved when the stream ends; and the
    /// settings it had opened, so all that changed meanwhile stays (`editor::over`).
    held: Option<(deck_core::deck::Settings, deck_core::deck::Settings)>,
    /// The working copy that last failed its check, so it isn't tried again until it
    /// changes.
    failed: Option<serde_json::Value>,
}

thread_local! {
    /// Where the settings file is, for Settings to say.
    static FILE: RefCell<String> = const { RefCell::new(String::new()) };
    /// The panel inside OBS's address, with its key, for Settings to show.
    static PANEL: RefCell<String> = const { RefCell::new(String::new()) };
    static DESK: RefCell<Desk> = RefCell::new(Desk::default());
    /// The palette's last picks, for its Recent group.
    static PICKED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// The view the window last drew, for the Deck screen's own changes.
    static LATEST: RefCell<View> = RefCell::new(View::default());
    /// The page last open in each sidebar group, for this run of the app.
    static GROUP_LAST: RefCell<Vec<(&'static str, &'static str)>> = const { RefCell::new(Vec::new()) };
    /// Decks read from a file, shown in Settings until Add decks or Cancel.
    static INCOMING: RefCell<Option<deck_core::share::Incoming>> = const { RefCell::new(None) };
    /// The deck file's copies, newest first, as Settings lists them.
    static BACKUPS: RefCell<Vec<deck_core::store::Backup>> = const { RefCell::new(Vec::new()) };
}

/// Closing the window: keep the answer the person asked to remember.
pub fn remember_close(engine: &Engine, choice: &str) {
    change_setting(engine, |s| {
        s.on_close = choice.to_string();
        Ok(())
    });
}

/// The window, made once with what never changes.
/// Where the top bar's parts are now (plan 6.6), for Windows to know which of it is the
/// caption; none while Windows' own title bar is on.
pub fn bar_shape(window: &AppWindow) -> Option<deck_system::frame::Bar> {
    if !window.get_own_bar() {
        return None;
    }
    let bar = window.global::<Bar>();
    let button = bar.get_button();
    let buttons = window.get_bar_buttons_x();
    let search = window.get_bar_search_x();
    Some(deck_system::frame::Bar {
        height: bar.get_height(),
        controls: vec![
            {
                let fold = window.get_bar_fold_x();
                (fold, fold + bar.get_fold())
            },
            (search, search + window.get_bar_search_w()),
            (buttons, buttons + button),
            (buttons + 2.0 * button, buttons + 3.0 * button),
        ],
        maximize: Some((buttons + button, buttons + 2.0 * button)),
    })
}

/// Hand the top bar to Windows once the window exists, and again whenever Windows makes
/// the window anew (after it was closed to the tray). Keep the timer for the app's life.
pub fn keep_bar(window: &AppWindow) -> slint::Timer {
    let shown = window.as_weak();
    let given = std::cell::Cell::new(0isize);
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(500),
        move || {
            let Some(window) = shown.upgrade() else {
                return;
            };
            // Windows light or dark, for the System look (plan 6.27): repaint on a change
            follow_system_theme(&window);
            let handle = crate::floats::handle(window.window());
            if handle == 0 || handle == given.get() {
                return;
            }
            let asking = window.as_weak();
            let hovering = window.as_weak();
            let taken = deck_system::frame::take_over(
                handle,
                move || asking.upgrade().and_then(|window| bar_shape(&window)),
                move |on| {
                    if let Some(window) = hovering.upgrade() {
                        window.set_max_hover(on);
                    }
                },
            );
            if taken {
                given.set(handle);
            }
        },
    );
    timer
}

pub fn window() -> Result<AppWindow, slint::PlatformError> {
    let window = AppWindow::new()?;
    window.set_app_name(deck_core::APP_NAME.into());
    window.set_version(deck_core::VERSION.into());
    window.set_publisher(deck_core::PUBLISHER.into());
    window.set_website(SharedString::from(
        deck_core::WEBSITE.trim_start_matches("https://"),
    ));
    name_words(&window.global::<KeyWords>());
    Ok(window)
}

/// Key names measure their longest word, so a larger text size never breaks one in two.
pub fn name_words(words: &KeyWords) {
    words.on_longest(|name| crate::words::longest_word(&name).into());
}

thread_local! {
    /// Whether this PC asks for Light effects: asked of Windows once, at start.
    static PC_ASKS_LIGHT: bool = deck_system::effects::wants_light();
}

fn pc_asks_light() -> bool {
    PC_ASKS_LIGHT.with(|asks| *asks)
}

thread_local! {
    /// The view's revision last drawn in full
    static DRAWN: Cell<Option<u64>> = const { Cell::new(None) };
}

/// Home: the stream's figures, the mic's level and what to do next.
fn show_home(window: &AppWindow, view: &View) {
    let home = words::home(view, Local::now());
    if let Some(on_air) = home.stats.first() {
        window.set_clock(on_air.value.as_str().into());
    }
    let mut home_shown = home_model(&home);
    let level = view.mic_level;
    home_shown.level = level.map(setup::level_share).unwrap_or(0.0) as f32;
    home_shown.level_shown = level.is_some() && view.settings.mic_guard.on;
    home_shown.hears = level.is_some_and(|db| db >= view.settings.mic_guard.threshold_db);
    home_shown.update = view
        .update
        .as_deref()
        .filter(|version| {
            !view.settings.quiet_mode && view.settings.update_later.as_str() != *version
        })
        .map(|version| format!("Version {version} is ready"))
        .unwrap_or_default()
        .into();
    home_shown.crashed = view.crash.is_some();
    let now = window.get_home();
    same_lists!(now, home_shown:
        stats, rings, checks_left, checks_right, problems, phones, decks, log, ticks, last_counts,
    );
    window.set_home(home_shown);
    show_needs_look(window, &home.stats);
    let now = home_widgets::Now {
        live: home.live,
        figures: !home.stats.is_empty(),
        last: !home.last_stream.is_empty(),
    };
    home_widgets::fill(window, view, &now);
}

/// Draw the next view whole, whatever its revision: for a view changed by hand.
pub fn draw_whole() {
    DRAWN.with(|drawn| drawn.set(None));
}

/// Home's live figures and the mic's level, the rest of Home as it was.
fn show_figures(window: &AppWindow, view: &View) {
    let words = words::home(view, Local::now());
    if let Some(on_air) = words.stats.first() {
        window.set_clock(on_air.value.as_str().into());
    }
    let fresh = home_model(&words);
    let mut home = window.get_home();
    home.stats = refresh(home.stats, fresh.stats.iter().collect());
    home.rings = refresh(home.rings, fresh.rings.iter().collect());
    show_needs_look(window, &words.stats);
    // The island's "Sent 100%" moves with the figures
    window.set_side(side_model(&words::side(view)));
    let level = view.mic_level;
    home.level = level.map(setup::level_share).unwrap_or(0.0) as f32;
    home.level_shown = level.is_some() && view.settings.mic_guard.on;
    home.hears = level.is_some_and(|db| db >= view.settings.mic_guard.threshold_db);
    window.set_home(home);
    show_stats(window, view);
}

/// The Stats page (final design): OBS's figures, the chart, this PC and one tip.
fn show_stats(window: &AppWindow, view: &View) {
    let words = crate::stats::stats(view, Local::now());
    let stat = |stat: &words::StatWords| Stat {
        label: stat.label.as_str().into(),
        value: stat.value.as_str().into(),
        sub: stat.sub.as_str().into(),
        tone: stat.tone.into(),
    };
    let old = window.get_stats();
    let room = f64::from(window.global::<ChartRoom>().get_width()).max(1.0);
    let line = |path: &str| SharedString::from(crate::stats::widened(path, room));
    let tab = STATS_TAB
        .with(|tab| tab.get())
        .unwrap_or_else(|| crate::stats::opens_on(view));
    let pc = crate::stats::pc_tab(view, tab.max(1), Local::now());
    window.set_stats(StatsModel {
        tab: tab as i32,
        pc_line: pc.line.as_str().into(),
        pc_line_tone: pc.line_tone.into(),
        pc_cards: refresh(old.pc_cards, pc.cards.iter().map(stat).collect()),
        cpu_chart: line(&pc.cpu_chart),
        gpu_chart: line(&pc.gpu_chart),
        pc_chart_from: pc.chart_from.as_str().into(),
        side_title: pc.side_title.as_str().into(),
        side: refresh(old.side, pc.side.iter().map(stat).collect()),
        pc_tip: pc.tip.as_str().into(),
        pc_tip_tone: pc.tip_tone.into(),
        on_phones: !view
            .settings
            .profile()
            .hide_tabs
            .iter()
            .any(|tab| tab == "stats"),
        note: words.note.as_str().into(),
        cards: refresh(old.cards, words.cards.iter().map(stat).collect()),
        chart: line(&words.chart),
        chart_room: room as f32,
        chart_top: words.chart_top.as_str().into(),
        usual: line(&words.usual),
        chart_from: words.chart_from.as_str().into(),
        dip: words.dip.as_str().into(),
        pc: refresh(old.pc, words.pc.iter().map(stat).collect()),
        tip: words.tip.as_str().into(),
        tip_tone: words.tip_tone.into(),
    });
}

/// Draw the view. Called on the window's own thread, each time the view changes.
pub fn show(window: &AppWindow, view: &View) {
    // Only a live figure changed: redraw those, not every page (plan 6.39)
    let figures_only =
        DRAWN.with(|drawn| drawn.replace(Some(view.revision)) == Some(view.revision));

    // A view changed by hand (the pictures) keeps its revision: draw it whole
    let figures_only = figures_only
        && LATEST.with(|latest| std::sync::Arc::ptr_eq(&latest.borrow().settings, &view.settings));
    if figures_only {
        show_figures(window, view);
        let mut settings = window.get_settings();
        let level = view.mic_level;
        settings.level = level.map(setup::level_share).unwrap_or(0.0) as f32;
        settings.level_shown = level.is_some();
        settings.hears = level.is_some_and(|db| db >= view.settings.mic_guard.threshold_db);
        window.set_settings(settings);
        LATEST.with(|latest| {
            let mut latest = latest.borrow_mut();
            latest.mic_level = view.mic_level;
            latest.stream = view.stream.clone();
            latest.obs_stats = view.obs_stats.clone();
            latest.speeds = view.speeds.clone();
        });
        return;
    }
    window.set_side(side_model(&words::side(view)));
    window.set_folded(view.settings.sidebar_folded);
    let panel = |name: &str| view.settings.deck_panels.iter().any(|shown| shown == name);
    window.set_deck_panels(DeckPanels {
        mic: panel("mic"),
        sounds: panel("sounds"),
        check: panel("check"),
        below: view.settings.panels_below,
    });
    window.set_own_bar(!view.settings.windows_bar);
    show_home(window, view);
    show_stats(window, view);
    window.set_mode(words::mode(view).into());
    show_phones(window, view);
    window.set_problem(view.problem.clone().unwrap_or_default().into());
    // Decks changed elsewhere while Edit deck is open: its copy takes them
    DESK.with(|desk| {
        if let Some(editor) = desk.borrow_mut().editor.as_mut() {
            editor.follow(&view.settings);
        }
    });
    window.set_first_run(!view.settings.welcomed);
    // Share and add decks' picture (final design): the deck in use's first page
    if window.get_picture_open() {
        deck_files::fill_picture(window, view);
    }
    // First-time tips (plan 6.73): none in first run or while live
    window.set_page_tips(model(
        crate::tips::unseen(
            &view.settings.seen_tips,
            view.settings.welcomed && !view.settings.tips_off && !view.settings.quiet_mode,
            words::live_any(&view.state),
        )
        .into_iter()
        .map(|(page, title, text)| PageTip {
            page: page.into(),
            title: title.into(),
            text: text.into(),
        })
        .collect(),
    ));
    if !view.settings.welcomed {
        show_first_run(window, view);
    }
    show_nav(window, view);
    window.set_settings(settings::in_place(window, settings_model(view)));
    window.set_countdown(view.settings.countdown as i32);
    window.global::<Theme>().set_light(
        words::effects_light(&view.settings.effects, pc_asks_light()) || words::battery_saver(view),
    );
    window
        .global::<Theme>()
        .set_still(view.settings.reduce_motion);
    paint(&window.global::<Theme>(), &painted(view));
    modes::menu(window, view);
    let mut sounds = sounds_model(view);
    window.set_panel_sounds(model(sounds.rows.iter().take(8).collect()));
    // The rows change in place: a new list remade the name box being typed in, and the
    // name jumped back to the old one mid-word (owner, 13 Dec)
    sounds.rows = refresh(window.get_sounds().rows, sounds.rows.iter().collect());
    window.set_sounds(sounds);
    show_after(window, view);
    show_giveaway(window, view);
    show_routines(window, view);
    LATEST.with(|latest| *latest.borrow_mut() = view.clone());
    // While editing, the editor's fields are drawn again only when OBS's names change,
    // so a box being typed in keeps its place
    let whole = DESK.with(|desk| {
        let mut desk = desk.borrow_mut();
        let names_changed = desk.names != view.names;
        desk.names = view.names.clone();
        desk.editor.is_none() || names_changed
    });
    redraw_deck(window, whole);
    if let Some(toast) = &view.toast {
        if window.get_toast_serial() != toast.serial as i32 {
            window.set_toast_text(toast.text.as_str().into());
            window.set_toast_ok(toast.ok);
            window.set_toast_serial(toast.serial as i32);
        }
    }
}

/// The sidebar's pages that show now, from the page list (plan 6.108): the top part with
/// the pages of open groups, the top part alone (folded), every page under a group, and
/// the end.
fn show_nav(window: &AppWindow, view: &View) {
    use deck_core::pages;
    let settings = &view.settings;
    let open = |group: &str| !settings.closed_groups.iter().any(|id| id == group);
    let row = |page: &pages::Page| NavRow {
        id: page.id.into(),
        label: page.name.into(),
        icon: page.icon.into(),
        group: page.group.into(),
        parent: page.parent.into(),
        expandable: pages::is_group(page),
        open: open(if page.parent.is_empty() {
            page.id
        } else {
            page.parent
        }),
    };
    let shown = pages::visible(settings);
    let main = shown.iter().filter(|page| !page.end);
    let wide = main
        .clone()
        .filter(|page| page.parent.is_empty() || open(page.parent))
        .map(|page| row(page))
        .collect();
    let top = main
        .clone()
        .filter(|page| page.parent.is_empty())
        .map(|page| row(page))
        .collect();
    let under = main
        .filter(|page| !page.parent.is_empty())
        .map(|page| row(page))
        .collect();
    // About is an item of Settings' own list, so it isn't a row here too
    let end = shown
        .iter()
        .filter(|page| page.end && page.id != "about")
        .map(|page| row(page));
    window.set_nav_main(refresh(window.get_nav_main(), wide));
    window.set_nav_top(refresh(window.get_nav_top(), top));
    window.set_nav_under(refresh(window.get_nav_under(), under));
    window.set_nav_end(refresh(window.get_nav_end(), end.collect()));
    // The page open now was switched off (here or from a phone): it goes where a link to it
    // would, and nothing in it is lost (plan 6.108)
    let now = window.get_page();
    if pages::is_off(settings, &now) {
        window.set_page(pages::landing(settings, &now, "").into());
        window.invoke_say_off(pages::find(&now).map_or("", |page| page.name).into());
    }
}

/// The Phones page: each phone, pairing and the phone asking to join.
fn show_phones(window: &AppWindow, view: &View) {
    window.set_phones(refresh(
        window.get_phones(),
        words::phones(view, Local::now())
            .iter()
            .map(|phone| PhoneItem {
                id: phone.id.as_str().into(),
                picked: is_picked(&phone.id),
                name: phone.name.as_str().into(),
                connected: phone.connected,
                status: phone.status.as_str().into(),
                detail: phone.detail.as_str().into(),
                job: phone.job.as_str().into(),
                job_part: phone.job_part.as_str().into(),
                meta: phone.meta.as_str().into(),
                network: phone.network.as_str().into(),
                battery: phone.battery.as_str().into(),
                battery_low: phone.battery_low,
                answers: phone.answers.as_str().into(),
                warn: phone.warn.as_str().into(),
                effects: phone.effects.as_str().into(),
                effects_note: phone.effects_note.as_str().into(),
            })
            .collect(),
    ));
    window.set_phone_scenes(model(
        view.names
            .scenes
            .iter()
            .map(|scene| scene.as_str().into())
            .collect(),
    ));
    window.set_phone_signs(model(
        deck_core::deck::DESK_SIGNS
            .iter()
            .map(|sign| (*sign).into())
            .collect(),
    ));
    window.set_pairing(view.pairing.is_some());
    if let Some(link) = &view.pairing {
        window.set_pair_qr(qr_for(link));
    }
    // The deck in a web browser (plan 9.19): its own code, made once per ticket
    match &view.browser_pairing {
        Some(link) => {
            if window.get_pair_browser_link() != link.as_str() {
                window.set_pair_browser_qr(qr_image(link));
                window.set_pair_browser_link(link.as_str().into());
            }
        }
        None => {
            window.set_pair_browser_link(SharedString::new());
            window.set_pair_browser_open(false);
        }
    }
    window.set_pair_done(view.just_paired.as_str().into());
    window.set_pair_where(words::pair_where(view).into());
    window.set_pair_warning(words::pair_warning(view).into());
    match &view.asking {
        Some(asking) => {
            window.set_asking_phone(asking.name.as_str().into());
            window.set_asking_code(words::code_words(&asking.code).into());
        }
        None => {
            window.set_asking_phone(SharedString::new());
            window.set_asking_code(SharedString::new());
        }
    }
}

/// First run: the starting decks and the first tap to try.
fn show_first_run(window: &AppWindow, view: &View) {
    let found = found(view);
    // The decks for your picks, made on the way to Your phone; the rest behind See all
    let yours = crate::templates::for_picks(&view.settings.uses).len();
    let decks: Vec<TemplateCard> = crate::templates::for_uses(&view.settings.uses)
        .into_iter()
        .filter(|template| template.id != "blank")
        .map(|template| TemplateCard {
            icons: model(
                template
                    .icons(&found)
                    .into_iter()
                    .take(12)
                    .map(|name| crate::icons::icon(name).into())
                    .collect(),
            ),
            ..template_card(
                template.id,
                template.name,
                template.line,
                template_icon(template.id),
                template.first_page(&found),
                template.obs,
            )
        })
        .enumerate()
        .map(|(at, card)| TemplateCard {
            first: at < yours,
            ..card
        })
        .collect();
    // The phone's picture: the deck picked, or the first one for your picks. A deck counts
    // as picked once it has keys: the empty one an app starts with has a name too
    let deck = view.settings.profile();
    let filled = deck.pages.iter().any(|page| !page.keys.is_empty());
    let shown = decks
        .iter()
        .find(|card| filled && card.name == deck.name.as_str());
    window.set_starting_shown(shown.or(decks.first()).cloned().unwrap_or_default());
    window.set_starting_decks(model(decks));
    // Your apps: those found in the Start menu, each with its use picked or not
    window.set_apps_found(model(
        crate::setup::apps_found(&view.apps)
            .into_iter()
            .map(|(name, adds, uses)| AppFound {
                name: name.into(),
                adds: adds.into(),
                r#use: uses.into(),
                use_on: view.settings.uses.iter().any(|u| u == uses),
            })
            .collect(),
    ));
    window.set_starting_deck(if filled {
        deck.name.as_str().into()
    } else {
        SharedString::new()
    });
    let (title, text) = words::first_tap_words(view);
    window.set_try_title(title.into());
    window.set_try_text(text.into());
    window.set_tried(view.first_tap.is_some());
    window.set_tried_ok(view.first_tap.as_ref().is_some_and(|tap| tap.ok));
}

pub(super) fn stretch_rows(stretches: &[words::StretchWords]) -> Vec<StretchRow> {
    stretches
        .iter()
        .map(|stretch| StretchRow {
            scene: stretch.scene.as_str().into(),
            share: stretch.share as f32 / 1000.0,
            length: stretch.length.as_str().into(),
            from: stretch.from.as_str().into(),
            index: stretch.index as i32,
            left_out: stretch.left_out,
        })
        .collect()
}

/// Quitting: Edit deck's last change, or a deck waiting for the stream to end, is saved now.
pub fn save_before_quit(window: &AppWindow) {
    deck_files::save_now(window, true);
}

/// Time on air ticks once a second while live, from OBS's own start time.
pub fn tick(window: &AppWindow, view: &View) {
    if !words::live_any(&view.state) {
        return;
    }
    if let Some(since) = words::live_any_since(&view.state) {
        let shown = words::clock(Local::now().timestamp() - since);
        if window.get_clock() != shown.as_str() {
            window.set_clock(shown.into());
        }
    }
}

/// Stats: Copy a report from the tab shown, and a tab picked by hand.
fn connect_stats(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    let weak = window.as_weak();
    window.on_copy_stats(move || {
        let tab = weak
            .upgrade()
            .map_or(0, |window| window.get_stats().tab.max(0) as usize);
        doing.copy_stats(tab);
    });
    let showing = engine.clone();
    let weak = window.as_weak();
    let changing = engine.clone();
    window.on_stats_on_phones(move |on| changing.show_stats_on_phones(on));
    window.on_stats_tab_picked(move |tab| {
        STATS_TAB.with(|picked| picked.set(usize::try_from(tab).ok()));
        if let Some(window) = weak.upgrade() {
            show_stats(&window, &showing.snapshot());
        }
    });
    // A chart's own width, once it's laid out: its line is worked out again for it, after the
    // layout is done
    let drawing = engine.clone();
    let weak = window.as_weak();
    window.global::<ChartRoom>().on_moved(move || {
        let (engine, weak) = (drawing.clone(), weak.clone());
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let room = window.global::<ChartRoom>().get_width();
            if (window.get_stats().chart_room - room).abs() > 0.5 {
                show_stats(&window, &engine.snapshot());
            }
        });
    });
}

/// The window's buttons, each sent to the engine.
/// First run's "Your apps" reads the Start menu once, on this PC.
fn read_apps_for_first_run(engine: &Engine) {
    if !engine.snapshot().settings.welcomed {
        engine.fetch_apps();
    }
}

pub fn connect(window: &AppWindow, engine: &Engine) {
    window.on_page_name(|id| deck_core::pages::title(&id).into());
    connect_stats(window, engine);
    read_apps_for_first_run(engine);
    window.on_parent_of(|id| {
        deck_core::pages::find(&id)
            .map_or("", |page| page.parent)
            .into()
    });
    // The page last open in each group, so a group opens where you left it (plan 6.108)
    let watching = engine.clone();
    window.on_page_shown(move |id| {
        // Stats reads OBS's figures every 2 seconds only while it is open
        watching.watch_stats(id == "stats");
        if id == "stats" {
            // It opens on what you're doing now, until a tab is picked by hand
            STATS_TAB.with(|picked| picked.set(None));
        }
        if let Some(page) = deck_core::pages::find(&id).filter(|page| !page.parent.is_empty()) {
            GROUP_LAST.with(|last| {
                let mut last = last.borrow_mut();
                last.retain(|(group, _)| *group != page.parent);
                last.push((page.parent, page.id));
            });
        }
    });
    window.on_landing(|id| {
        let last = GROUP_LAST.with(|last| {
            last.borrow()
                .iter()
                .find(|(group, _)| *group == id.as_str())
                .map_or("", |(_, page)| *page)
        });
        LATEST
            .with(|latest| deck_core::pages::landing(&latest.borrow().settings, &id, last))
            .into()
    });
    window.on_off_name(|id| {
        LATEST
            .with(|latest| {
                deck_core::pages::is_off(&latest.borrow().settings, &id)
                    .then(|| deck_core::pages::find(&id).map_or("", |page| page.name))
            })
            .unwrap_or_default()
            .into()
    });
    // A palette pick goes only to a page that shows now
    window.on_page_of(|id| {
        if crate::palette::setting_of(&id).is_some() {
            return "settings".into();
        }
        LATEST
            .with(|latest| deck_core::pages::picked(&latest.borrow().settings, &id))
            .map_or("", |page| page.id)
            .into()
    });
    let doing = engine.clone();
    window.on_panic(move || doing.panic());
    let doing = engine.clone();
    window.on_undo(move || doing.undo());
    let doing = engine.clone();
    window.on_go_live(move || doing.go_live(false));
    connect_sure(window, engine);
    let doing = engine.clone();
    window.on_fix(move |what| doing.fix(&what));
    let doing = engine.clone();
    window.on_use_deck(move |name| doing.use_deck(&name));
    let doing = engine.clone();
    let doing_tips = engine.clone();
    let doing_again = engine.clone();
    window.on_tip_seen(move |page| {
        change_setting(&doing_tips, |settings| {
            if !settings.seen_tips.iter().any(|seen| seen == page.as_str()) {
                settings.seen_tips.push(page.to_string());
            }
            Ok(())
        });
    });
    window.on_show_tips_again(move || {
        change_setting(&doing_again, |settings| {
            settings.seen_tips.clear();
            settings.tips_off = false;
            Ok(())
        });
    });
    window.on_first_run_done(move || {
        // Setup skipped before a deck was picked: a ready one all the same, never an empty
        // page (hand test: the phone then said to finish a setup that had gone)
        let (bare, found) = LATEST.with(|latest| {
            let latest = latest.borrow();
            let bare = (latest.settings.profiles.iter())
                .all(|deck| deck.pages.iter().all(|page| page.keys.is_empty()));
            (bare, found(&latest))
        });
        if bare {
            let id = first_deck(&found);
            if let Err(problem) = doing.pick_starting_deck(id, &found) {
                doing.tell(false, problem);
            }
        }
        change_setting(&doing, |settings| {
            settings.welcomed = true;
            Ok(())
        });
    });
    let doing = engine.clone();
    window.on_make_starting_decks(move || {
        let (uses, found) = LATEST.with(|latest| {
            let latest = latest.borrow();
            (latest.settings.uses.clone(), found(&latest))
        });
        if let Err(problem) = doing.make_starting_decks(&uses, &found) {
            doing.tell(false, problem);
        }
    });
    let doing = engine.clone();
    window.on_pick_starting_deck(move |id| {
        let found = LATEST.with(|latest| found(&latest.borrow()));
        if let Err(problem) = doing.pick_starting_deck(&id, &found) {
            doing.tell(false, problem);
        }
    });
    connect_phones(window, engine);
    connect_deck(window, engine);
    connect_help(window, engine);
    connect_sounds(window, engine);
    connect_after(window, engine);
    connect_giveaway(window, engine);
    connect_routines(window, engine);
    connect_settings(window, engine);
    modes::connect(window, engine);
    home_widgets::connect(window, engine);
}

/// The deck for who skipped setup: their scenes where OBS is open, everyday keys elsewhere.
fn first_deck(found: &crate::templates::Found) -> &'static str {
    if found.scenes.is_empty() {
        "everyday"
    } else {
        "streaming"
    }
}

/// Phones and Add a phone.
fn connect_phones(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_add_phone(move || {
        doing.show_pairing();
    });
    let doing = engine.clone();
    window.on_close_pairing(move || doing.hide_pairing());
    let doing = engine.clone();
    window.on_copy_browser_link(move || doing.copy_browser_link());
    let doing = engine.clone();
    window.on_answer_pairing(move |yes| {
        doing.answer_pairing(yes);
    });
    let doing = engine.clone();
    window.on_rename_phone(move |id, name| match doing.rename_phone(&id, &name) {
        Ok(_) => SharedString::new(),
        Err(problem) => problem.into(),
    });
    let doing = engine.clone();
    window.on_phones_shown(move || doing.fetch_names()); // the tally light's scenes
    let doing = engine.clone();
    window.on_set_phone_job(move |id, job, part| {
        change_setting(&doing, |settings| {
            let job = LATEST.with(|latest| words::phone_job(&latest.borrow(), &job, &part))?;
            match job {
                Some(job) => settings.phone_jobs.insert(id.to_string(), job),
                None => settings.phone_jobs.remove(id.as_str()),
            };
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_forget_phone(move |id| {
        doing.forget_phone(&id);
    });
    let doing = engine.clone();
    window.on_set_phone_effects(move |id, effects| {
        if let Err(problem) = doing.set_phone_effects(&id, &effects) {
            doing.tell(false, problem);
        }
    });
    let doing = engine.clone();
    window.on_identify_phone(move |id| {
        if let Err(problem) = doing.identify_phone(&id) {
            doing.tell(false, problem);
        }
    });
}

thread_local! {
    /// The mic's level is read while (Home, Settings) shows it.
    static LEVEL_ON: RefCell<(bool, bool)> = const { RefCell::new((true, false)) };
    /// After the stream's words last drawn: the page is drawn again only when they
    /// change, so a mark being renamed keeps its box.
    static AFTER_SHOWN: RefCell<Option<words::AfterWords>> = const { RefCell::new(None) };
    static GIVEAWAY_SHOWN: RefCell<Option<words::GiveawayWords>> = const { RefCell::new(None) };
    static GIVEAWAY_TICK: RefCell<Option<slint::Timer>> = const { RefCell::new(None) };
}

/// Help (plan 6.66): the ? beside the page's name, or F1, opens the page's help; "More on
/// the website" opens its guide in the browser.
fn connect_help(window: &AppWindow, engine: &Engine) {
    let weak = window.as_weak();
    window.on_open_help(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let editing = DESK.with(|desk| desk.borrow().editor.is_some());
        let topic = crate::help::topic(
            window.get_page().as_str(),
            editing,
            window.get_settings_category().max(0) as usize,
        );
        window.set_help(HelpTopic {
            title: topic.title.into(),
            line: topic.line.into(),
            steps: model(topic.steps.iter().map(|step| (*step).into()).collect()),
            words: model(
                topic
                    .words
                    .iter()
                    .map(|(name, meaning)| HelpWord {
                        name: (*name).into(),
                        meaning: (*meaning).into(),
                    })
                    .collect(),
            ),
        });
        window.set_help_open(true);
    });
    let doing = engine.clone();
    window.on_home_update_later(move || doing.update_later());
    let doing = engine.clone();
    window.on_copy_error_report(move || doing.copy_crash_report());
    let doing = engine.clone();
    window.on_copy_problem_report(move |did, happened, with_log| {
        doing.copy_problem_report(&did, &happened, with_log);
    });
    let doing = engine.clone();
    window.on_forget_error_report(move || doing.forget_crash());
    let doing = engine.clone();
    window.on_open_site(move |what| {
        let page = match what.as_str() {
            "guide" => "guide.html",
            "new" => "whats-new.html",
            "licenses" => "licenses.html",
            _ => "#help",
        };
        doing.open_guide(format!("{}/{page}", deck_core::WEBSITE));
    });
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_open_guide(move || {
        if let Some(window) = weak.upgrade() {
            let editing = DESK.with(|desk| desk.borrow().editor.is_some());
            let topic = crate::help::topic(
                window.get_page().as_str(),
                editing,
                window.get_settings_category().max(0) as usize,
            );
            doing.open_guide(crate::help::guide_url(topic));
        }
    });
}

/// Read Windows' light or dark setting through the window; repaint when it changed and
/// the person picked System.
fn follow_system_theme(window: &AppWindow) {
    use slint::winit_030::WinitWindowAccessor;
    let Some(light) = window.window().with_winit_window(|winit| {
        winit.theme() == Some(slint::winit_030::winit::window::Theme::Light)
    }) else {
        return;
    };
    let before = SYSTEM_LIGHT.swap(light, std::sync::atomic::Ordering::Relaxed);
    if before != light {
        LATEST.with(|latest| {
            let view = latest.borrow();
            if view.settings.look == "system" {
                paint(&window.global::<Theme>(), &painted(&view));
            }
        });
    }
}

/// Windows is set to light (for the System look, plan 6.27); found when the window opens.
pub static SYSTEM_LIGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The settings to paint with: a mode with its own accent (final design, Settings › Modes)
/// lends it while it's on.
pub fn painted(view: &View) -> std::borrow::Cow<'_, deck_core::deck::Settings> {
    let accent = view.mode.as_deref().and_then(|id| {
        view.settings
            .modes
            .iter()
            .find(|mode| mode.id == id && !mode.accent.is_empty())
            .map(|mode| mode.accent.clone())
    });
    match accent {
        Some(accent) if crate::looks::ACCENTS.iter().any(|a| a.id == accent) => {
            let mut settings = (*view.settings).clone();
            settings.accent = accent;
            std::borrow::Cow::Owned(settings)
        }
        _ => std::borrow::Cow::Borrowed(&view.settings),
    }
}

/// Settings › Look: the window's surfaces, text and accent. Red, green and yellow stay.
/// The mini deck's window takes the same look (it has a Theme of its own).
pub fn paint(theme: &Theme, settings: &deck_core::deck::Settings) {
    use crate::looks::Rgb;
    let system_light = SYSTEM_LIGHT.load(std::sync::atomic::Ordering::Relaxed);
    let look = crate::looks::with_contrast(
        crate::looks::resolve(&settings.look, system_light),
        &settings.contrast,
    );
    theme.set_glow(settings.glow);
    theme.set_festive(deck_core::season::on(
        settings.festive,
        deck_core::season::today(),
    ));
    theme.set_festive_calm(settings.festive_calm);
    let (accent, _) =
        crate::looks::accent_for(&settings.accent, settings.accent_hue, settings.accent_light);
    let rgb = |c: Rgb| slint::Color::from_argb_encoded(0xFF00_0000 | c);
    // Mono draws every key as a white outline (final design, looks)
    let key_style = if look.id == "mono" {
        "outline"
    } else {
        settings.key_style.as_str()
    };
    theme.set_key_style(key_style.into());
    theme.set_key_round(deck_core::looks::key_round(&settings.key_shape));
    theme.set_key_space(deck_core::looks::key_space(&settings.key_spacing));
    theme.set_text_scale(f32::from(settings.text_size) / 100.0);
    theme.set_bg(rgb(look.bg));
    theme.set_surface_1(rgb(look.surface_1));
    theme.set_surface_2(rgb(look.surface_2));
    theme.set_surface_3(rgb(look.surface_3));
    theme.set_sunken(rgb(look.sunken));
    theme.set_line(rgb(look.line));
    theme.set_card_outline(look.card_outline);
    theme.set_line_2(rgb(look.line_2));
    theme.set_line_strong(rgb(look.line_strong));
    theme.set_text(rgb(look.text));
    theme.set_text_2(rgb(look.text_2));
    theme.set_text_3(rgb(look.text_3));
    theme.set_glow_top(rgb(look.glow_top));
    theme.set_card_top(rgb(look.card.0));
    theme.set_card_bottom(rgb(look.card.1));
    theme.set_card_raised_top(rgb(look.card_raised.0));
    theme.set_card_raised_bottom(rgb(look.card_raised.1));
    theme.set_button_top(rgb(look.button.0));
    theme.set_button_bottom(rgb(look.button.1));
    theme.set_button_hover_top(rgb(look.button_hover.0));
    theme.set_button_hover_bottom(rgb(look.button_hover.1));
    theme.set_sidebar_top(rgb(look.sidebar.0));
    theme.set_sidebar_bottom(rgb(look.sidebar.1));
    // The page's edge: a soft line in every look, never Midnight's dark one on a light page
    theme.set_sidebar_edge(rgb(if look.day { look.line } else { look.line_2 }));
    theme.set_nav_on_top(rgb(look.nav_on.0));
    theme.set_nav_on_bottom(rgb(look.nav_on.1));
    theme.set_accent(rgb(accent.accent));
    theme.set_accent_hi(rgb(accent.hi));
    theme.set_accent_lo(rgb(accent.lo));
    let soft = accent.soft;
    theme.set_accent_soft(slint::Color::from_argb_u8(
        (soft & 0xFF) as u8,
        (soft >> 24) as u8,
        (soft >> 16 & 0xFF) as u8,
        (soft >> 8 & 0xFF) as u8,
    ));
    theme.set_accent_line(rgb(accent.line));
    theme.set_on_accent(rgb(crate::looks::on_accent(accent.accent)));
    let link = crate::looks::link_for(&look, &accent);
    theme.set_link(rgb(link));
    theme.set_focus(rgb(link));
    theme.set_day(look.day);
    theme.set_live_text(rgb(look.live_text));
    theme.set_ok_text(rgb(look.ok_text));
    theme.set_warn_text(rgb(look.warn_text));
    match crate::looks::bright_primary(&settings.accent) {
        Some((top, bottom, hover_top, hover_bottom, words)) => {
            theme.set_primary_top(rgb(top));
            theme.set_primary_bottom(rgb(bottom));
            theme.set_primary_hover_top(rgb(hover_top));
            theme.set_primary_hover_bottom(rgb(hover_bottom));
            theme.set_on_primary(rgb(words));
        }
        None => {
            theme.set_primary_top(rgb(accent.hi));
            theme.set_primary_bottom(rgb(accent.lo));
            theme.set_primary_hover_top(rgb(accent.primary_hover.0));
            theme.set_primary_hover_bottom(rgb(accent.primary_hover.1));
            theme.set_on_primary(rgb(0xFFFFFF));
        }
    }
}

/// Windows' own file picker, held by the app's window: it stays in front, and the window
/// waits for it. With nothing holding it, one click on the app put it behind, out of sight,
/// and the app looked stuck (seen on Windows, 24 December 2026).
#[cfg(windows)]
fn picker(window: &slint::Weak<AppWindow>) -> rfd::FileDialog {
    match window.upgrade() {
        Some(window) => rfd::FileDialog::new().set_parent(&window.window().window_handle()),
        None => rfd::FileDialog::new(),
    }
}

thread_local! {
    /// The app's folder, where key pictures are kept, and the ones already read.
    static PICTURES: RefCell<(std::path::PathBuf, std::collections::HashMap<String, Option<Shown>>)> =
        RefCell::new(Default::default());
}

/// A key picture as the window holds it: the image, and its frames and each frame's time.
type Shown = (slint::Image, (i32, i32));

/// A key's own picture, as the window draws it; `None` if it isn't on this PC (a deck
/// shared from another PC): then the key shows its usual icon. A moving picture (plan 9.16)
/// is its whole strip, played by [`own_motion`].
pub fn own_picture(id: &str) -> Option<slint::Image> {
    picture_entry(id).map(|(image, _)| image)
}

/// How a key's own picture plays: its frames and each frame's time; (1, 0) for a still one.
pub fn own_motion(id: &str) -> (i32, i32) {
    picture_entry(id).map_or((1, 0), |(_, motion)| motion)
}

fn picture_entry(id: &str) -> Option<Shown> {
    PICTURES.with(|pictures| {
        let mut pictures = pictures.borrow_mut();
        let folder = pictures.0.clone();
        pictures
            .1
            .entry(id.to_string())
            .or_insert_with(|| {
                let (width, height, rgba) = deck_core::pictures::pixels(&folder, id)?;
                let buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                    &rgba, width, height,
                );
                let motion = deck_core::pictures::motion(&folder, id)
                    .filter(|motion| height % motion.frames == 0)
                    .map_or((1, 0), |motion| (motion.frames as i32, motion.ms as i32));
                Some((slint::Image::from_rgba8(buffer), motion))
            })
            .clone()
    })
}

/// The person's own picture (Settings › Profile), when this PC has it: still.
fn me_picture(settings: &deck_core::deck::Settings) -> Option<slint::Image> {
    let id = deck_core::pictures::id_of(&settings.me_picture)?;
    let folder = PICTURES.with(|pictures| pictures.borrow().0.clone());
    let (width, height, rgba) = deck_core::pictures::still_pixels(&folder, id)?;
    let buffer =
        slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&rgba, width, height);
    Some(slint::Image::from_rgba8(buffer))
}

/// A scene's picture for a key, as the window draws it.
fn picture_image(picture: &deck_core::ppm::Picture) -> slint::Image {
    let buffer = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::clone_from_slice(
        &picture.rgb,
        picture.width,
        picture.height,
    );
    slint::Image::from_rgb8(buffer)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Plan 6.76: a live figure changing must not rebuild the rows on screen
    #[test]
    fn a_list_of_the_same_length_is_changed_in_place() {
        let first = model(vec![1, 2, 3]);
        let same = refresh(first.clone(), vec![1, 5, 3]);
        assert!(same == first, "the same list, so the cards on screen stay");
        assert_eq!(same.row_data(1), Some(5));
        let longer = refresh(first.clone(), vec![1, 2, 3, 4]);
        assert!(longer != first, "a phone came, so a new list");
        assert_eq!(longer.row_count(), 4);
    }
}
