//! The window: the engine's view drawn with the words of `words.rs`, and the window's
//! buttons wired to the engine. Nothing here decides anything; it only shows and asks.

use std::cell::RefCell;
use std::rc::Rc;

use chrono::Local;
use qrcodegen::{QrCode, QrCodeEcc};
use slint::{
    ComponentHandle, Image, Model, ModelRc, Rgb8Pixel, SharedPixelBuffer, SharedString, VecModel,
};

use deck_core::actions::{action_type, PACKS};

use crate::editor::{self, Editor};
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

/// The QR code a phone pairs with: one pixel per module, a quiet edge of four, dark on
/// white (cameras read that best). The window draws it large with sharp edges.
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
    deck: usize,
    page: usize,
    editor: Option<Editor>,
    library_open: bool,
    adding: bool,
    query: String,
    group: String,
    problems: Vec<String>,
    /// The deck shown follows the one on the phones until the person picks another.
    picked: bool,
    /// OBS's names the editor's fields last offered.
    names: crate::view::ObsNames,
}

thread_local! {
    static DESK: RefCell<Desk> = RefCell::new(Desk::default());
    /// The view the window last drew, for the Deck screen's own changes.
    static LATEST: RefCell<View> = RefCell::new(View::default());
}

fn colour(rgb: Option<(u8, u8, u8)>) -> slint::Color {
    let (r, g, b) = rgb.unwrap_or((0, 0, 0));
    slint::Color::from_rgb_u8(r, g, b)
}

const ALL_GROUPS: &str = "All groups";

/// The Deck screen's model: the live deck, or the editor's working copy.
fn deck_model(view: &View, desk: &mut Desk) -> DeckModel {
    let settings = match &desk.editor {
        Some(editor) => editor.settings().clone(),
        None => (*view.settings).clone(),
    };
    if !desk.picked && desk.editor.is_none() {
        desk.deck = settings.active;
    }
    let (deck, page, selected) = match &desk.editor {
        Some(editor) => (editor.deck, editor.page, editor.key),
        None => {
            desk.deck = desk.deck.min(settings.profiles.len().saturating_sub(1));
            let pages = settings.profiles[desk.deck].pages.len();
            desk.page = desk.page.min(pages.saturating_sub(1));
            (desk.deck, desk.page, None)
        }
    };
    let profile = &settings.profiles[deck];
    let keys = &profile.pages[page].keys;
    let tiles: Vec<KeyTile> = words::tiles(keys, view)
        .into_iter()
        .map(|tile| KeyTile {
            id: tile.id.as_str().into(),
            label: tile.label.as_str().into(),
            icon: tile.icon.into(),
            state: tile.state.as_str().into(),
            tone: tile.tone.into(),
            has_color: tile.color.is_some(),
            color: colour(tile.color),
            folder: tile.folder,
        })
        .collect();
    let key = selected.and_then(|index| keys.get(index));
    let action = key.and_then(|key| key.steps().first());
    let kind = action.and_then(|action| action_type(&action.id));
    let fields: Vec<FieldItem> = match (key, action) {
        (Some(key), Some(action)) if key.steps().len() == 1 => words::fields(action, view)
            .into_iter()
            .map(|field| FieldItem {
                name: field.name.as_str().into(),
                label: field.label.as_str().into(),
                kind: field.kind.into(),
                value: field.value.as_str().into(),
                choices: model(field.choices.iter().map(|c| c.as_str().into()).collect()),
                required: field.required,
                hint: field.hint.as_str().into(),
            })
            .collect(),
        _ => Vec::new(),
    };
    let library: Vec<LibraryItem> = if desk.library_open {
        editor::library(&desk.query, &desk.group)
            .into_iter()
            .map(|kind| LibraryItem {
                id: kind.id.into(),
                label: kind.label.into(),
                group: editor::pack_name(kind.pack).into(),
                pc_only: kind.laptop_only,
            })
            .collect()
    } else {
        Vec::new()
    };
    let mut groups = vec![SharedString::from(ALL_GROUPS)];
    groups.extend(PACKS.iter().map(|(_, name)| SharedString::from(*name)));
    DeckModel {
        decks: model(
            settings
                .profiles
                .iter()
                .map(|p| p.name.as_str().into())
                .collect(),
        ),
        deck: deck as i32,
        in_use: deck == settings.active,
        pages: model(
            profile
                .pages
                .iter()
                .map(|p| p.name.as_str().into())
                .collect(),
        ),
        page: page as i32,
        keys: model(tiles),
        editing: desk.editor.is_some(),
        changed: desk.editor.as_ref().is_some_and(Editor::changed),
        selected: selected.map(|index| index as i32).unwrap_or(-1),
        key_label: key.map(|k| k.label.as_str()).unwrap_or_default().into(),
        key_color: key.map(|k| k.color.as_str()).unwrap_or_default().into(),
        key_action: kind.map(|k| k.label).unwrap_or_default().into(),
        key_group: kind
            .map(|k| editor::pack_name(k.pack))
            .unwrap_or_default()
            .into(),
        key_folder: key.is_some_and(|k| k.is_folder()),
        key_steps: key.map(|k| k.steps().len() as i32).unwrap_or(0),
        key_pc_only: kind.is_some_and(|k| k.laptop_only),
        fields: model(fields),
        library_open: desk.library_open,
        adding: desk.adding,
        library: model(library),
        groups: model(groups),
        group: if desk.group.is_empty() {
            ALL_GROUPS.into()
        } else {
            editor::pack_name(&desk.group).into()
        },
        deck_name: profile.name.as_str().into(),
        page_name: profile.pages[page].name.as_str().into(),
        problems: model(desk.problems.iter().map(|p| p.as_str().into()).collect()),
    }
}

/// Draw the Deck screen again after one of its own changes. `whole`: false keeps the
/// editor's fields as they are, so typing in one never loses its place.
fn redraw_deck(window: &AppWindow, whole: bool) {
    let next = LATEST
        .with(|latest| DESK.with(|desk| deck_model(&latest.borrow(), &mut desk.borrow_mut())));
    if whole {
        window.set_deck(next);
    } else {
        let mut now = window.get_deck();
        now.keys = next.keys;
        now.changed = next.changed;
        now.problems = next.problems;
        window.set_deck(now);
    }
}

/// Do something to the editor's working copy; a problem is shown above the keys.
fn edit(window: &AppWindow, whole: bool, change: impl FnOnce(&mut Editor) -> Result<(), String>) {
    DESK.with(|desk| {
        let mut desk = desk.borrow_mut();
        if let Some(editor) = desk.editor.as_mut() {
            desk.problems = match change(editor) {
                Ok(()) => Vec::new(),
                Err(problem) => vec![problem],
            };
        }
    });
    redraw_deck(window, whole);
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
    window.set_phones(model(
        words::phones(view, now)
            .iter()
            .map(|phone| PhoneItem {
                id: phone.id.as_str().into(),
                name: phone.name.as_str().into(),
                connected: phone.connected,
                status: phone.status.as_str().into(),
                detail: phone.detail.as_str().into(),
            })
            .collect(),
    ));
    window.set_pairing(view.pairing.is_some());
    if let Some(link) = &view.pairing {
        window.set_pair_qr(qr_for(link));
    }
    window.set_pair_where(words::pair_where(view).into());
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
    window.set_problem(view.problem.clone().unwrap_or_default().into());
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
    let doing = engine.clone();
    window.on_add_phone(move || {
        doing.show_pairing();
    });
    let doing = engine.clone();
    window.on_close_pairing(move || doing.hide_pairing());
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
    window.on_forget_phone(move |id| {
        doing.forget_phone(&id);
    });
    connect_deck(window, engine);
}

/// The Deck screen's buttons: viewing, then the editor.
fn connect_deck(window: &AppWindow, engine: &Engine) {
    let weak = window.as_weak();
    let on = move |work: fn(&AppWindow)| {
        let weak = weak.clone();
        move || {
            if let Some(window) = weak.upgrade() {
                work(&window);
            }
        }
    };
    let weak = window.as_weak();
    window.on_deck_picked(move |index| {
        DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            desk.problems.clear();
            match desk.editor.as_mut() {
                Some(editor) => editor.open_deck(index as usize),
                None => {
                    desk.deck = index as usize;
                    desk.page = 0;
                    desk.picked = true;
                }
            }
        });
        if let Some(window) = weak.upgrade() {
            redraw_deck(&window, true);
        }
    });
    let weak = window.as_weak();
    window.on_page_picked(move |index| {
        DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            match desk.editor.as_mut() {
                Some(editor) => editor.open_page(index as usize),
                None => desk.page = index as usize,
            }
        });
        if let Some(window) = weak.upgrade() {
            redraw_deck(&window, true);
        }
    });
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_key_clicked(move |index| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let editing = DESK.with(|desk| desk.borrow().editor.is_some());
        if editing {
            DESK.with(|desk| {
                let mut desk = desk.borrow_mut();
                desk.library_open = false;
                if let Some(editor) = desk.editor.as_mut() {
                    editor.select(Some(index as usize));
                }
            });
            redraw_deck(&window, true);
            return;
        }
        // Viewing: run the key, as a phone would, if its deck is on the phones
        let model = window.get_deck();
        let Some(key) = model.keys.row_data(index as usize) else {
            return;
        };
        let problem = if !model.in_use {
            Some("This deck isn't on your phones. Use this deck to run its keys.")
        } else if key.folder {
            Some("A folder opens its keys on the phone.")
        } else {
            doing.press(&key.id);
            None
        };
        DESK.with(|desk| {
            desk.borrow_mut().problems = problem.map(|p| vec![p.to_string()]).unwrap_or_default()
        });
        redraw_deck(&window, true);
    });
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_use_shown_deck(move || {
        if let Some(window) = weak.upgrade() {
            let model = window.get_deck();
            if let Some(name) = model.decks.row_data(model.deck as usize) {
                doing.use_deck(&name);
            }
            DESK.with(|desk| {
                let mut desk = desk.borrow_mut();
                desk.picked = false;
                desk.problems.clear();
            });
        }
    });
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_edit_deck(move || {
        let settings = LATEST.with(|latest| (*latest.borrow().settings).clone());
        DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            let mut editor = Editor::new(settings);
            editor.open_deck(desk.deck);
            editor.open_page(desk.page);
            desk.editor = Some(editor);
            desk.library_open = false;
            desk.problems.clear();
        });
        doing.fetch_names(); // OBS's scenes and sources, for the fields
        if let Some(window) = weak.upgrade() {
            redraw_deck(&window, true);
        }
    });
    window.on_cancel_edit(on(|window| {
        DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            if let Some(editor) = desk.editor.take() {
                desk.deck = editor.deck;
                desk.page = editor.page;
            }
            desk.library_open = false;
            desk.problems.clear();
        });
        redraw_deck(window, true);
    }));
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_save_deck(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let checked = DESK.with(|desk| desk.borrow().editor.as_ref().map(Editor::check));
        match checked {
            Some(Ok(settings)) => match doing.save_settings(settings) {
                Ok(()) => DESK.with(|desk| {
                    let mut desk = desk.borrow_mut();
                    if let Some(editor) = desk.editor.take() {
                        desk.deck = editor.deck;
                        desk.page = editor.page;
                        desk.picked = editor.deck != editor.settings().active;
                    }
                    desk.library_open = false;
                    desk.problems.clear();
                }),
                Err(problem) => DESK.with(|desk| desk.borrow_mut().problems = vec![problem]),
            },
            Some(Err(problems)) => DESK.with(|desk| desk.borrow_mut().problems = problems),
            None => {}
        }
        redraw_deck(&window, true);
    });
    window.on_add_key(on(|window| {
        DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            desk.library_open = true;
            desk.adding = true;
            desk.query.clear();
            desk.group.clear();
        });
        redraw_deck(window, true);
    }));
    window.on_change_action(on(|window| {
        DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            desk.library_open = true;
            desk.adding = false;
            desk.query.clear();
            desk.group.clear();
        });
        redraw_deck(window, true);
    }));
    let weak = window.as_weak();
    window.on_library_search(move |words| {
        DESK.with(|desk| desk.borrow_mut().query = words.to_string());
        if let Some(window) = weak.upgrade() {
            // Only the list changes: the search box keeps its place
            let next = LATEST.with(|latest| {
                DESK.with(|desk| deck_model(&latest.borrow(), &mut desk.borrow_mut()))
            });
            let mut now = window.get_deck();
            now.library = next.library;
            window.set_deck(now);
        }
    });
    let weak = window.as_weak();
    window.on_library_group(move |name| {
        let pack = PACKS
            .iter()
            .find(|(_, shown)| *shown == name.as_str())
            .map(|(id, _)| id.to_string())
            .unwrap_or_default();
        DESK.with(|desk| desk.borrow_mut().group = pack);
        if let Some(window) = weak.upgrade() {
            let next = LATEST.with(|latest| {
                DESK.with(|desk| deck_model(&latest.borrow(), &mut desk.borrow_mut()))
            });
            let mut now = window.get_deck();
            now.library = next.library;
            now.group = next.group;
            window.set_deck(now);
        }
    });
    let weak = window.as_weak();
    window.on_library_pick(move |id| {
        let adding = DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            desk.library_open = false;
            desk.adding
        });
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| {
                if adding {
                    editor.add_key(&id)
                } else {
                    editor.set_action(&id)
                }
            });
        }
    });
    window.on_library_close(on(|window| {
        DESK.with(|desk| desk.borrow_mut().library_open = false);
        redraw_deck(window, true);
    }));
    let weak = window.as_weak();
    window.on_set_label(move |text| {
        if let Some(window) = weak.upgrade() {
            edit(&window, false, |editor| editor.set_label(&text));
        }
    });
    let weak = window.as_weak();
    window.on_set_color(move |name| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.set_color(&name));
        }
    });
    let weak = window.as_weak();
    window.on_set_field(move |name, value| {
        if let Some(window) = weak.upgrade() {
            edit(&window, false, |editor| editor.set_field(&name, &value));
        }
    });
    let weak = window.as_weak();
    window.on_move_key(move |by| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| {
                editor.move_key(by as isize);
                Ok(())
            });
        }
    });
    window.on_remove_key(on(|window| edit(window, true, Editor::remove_key)));
    window.on_add_page(on(|window| edit(window, true, Editor::add_page)));
    let weak = window.as_weak();
    window.on_rename_page(move |name| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.rename_page(&name));
        }
    });
    window.on_remove_page(on(|window| edit(window, true, Editor::remove_page)));
    window.on_add_deck(on(|window| edit(window, true, Editor::add_deck)));
    let weak = window.as_weak();
    window.on_rename_deck(move |name| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.rename_deck(&name));
        }
    });
    window.on_remove_deck(on(|window| edit(window, true, Editor::remove_deck)));
}
