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
        phones: side.phones.as_str().into(),
        phones_ok: side.phones_ok,
        phones_online: side.phones_online as i32,
    }
}

fn home_model(home: &HomeWords) -> HomeModel {
    HomeModel {
        level: 0.0,
        level_shown: false,
        hears: false,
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
        stretches: model(
            home.stretches
                .iter()
                .map(|stretch| StretchRow {
                    scene: stretch.scene.as_str().into(),
                    share: stretch.share as f32 / 1000.0,
                    length: stretch.length.as_str().into(),
                })
                .collect(),
        ),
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
    /// Decks read from a file, shown in Settings until Add decks or Cancel.
    static INCOMING: RefCell<Option<deck_core::share::Incoming>> = const { RefCell::new(None) };
    /// The deck file's copies, newest first, as Settings lists them.
    static BACKUPS: RefCell<Vec<deck_core::store::Backup>> = const { RefCell::new(Vec::new()) };
}

/// Settings drawn again from the last view, after a change to files or backups.
fn redraw_settings(window: &AppWindow) {
    let model = LATEST.with(|latest| settings_model(&latest.borrow()));
    window.set_settings(model);
}

fn read_backups(engine: &Engine) {
    let list = engine.backups();
    BACKUPS.with(|backups| *backups.borrow_mut() = list);
}

pub(crate) fn colour(rgb: Option<(u8, u8, u8)>) -> slint::Color {
    let (r, g, b) = rgb.unwrap_or((0, 0, 0));
    slint::Color::from_rgb_u8(r, g, b)
}

const ALL_GROUPS: &str = "All groups";

/// The Deck screen's model: the live deck, or the editor's working copy.
/// About how wide the deck tabs, a thin line and the page tabs are on one row, in logical
/// pixels: each tab's icon and padding, and its name (plan 6.97). Generous, so a row that
/// is said to fit does.
pub fn tab_row_width<'a>(
    decks: impl Iterator<Item = &'a str>,
    pages: impl Iterator<Item = &'a str>,
) -> f32 {
    let tab = |name: &str| 46.0 + 8.0 * name.chars().count() as f32;
    decks.map(tab).sum::<f32>() + 25.0 + pages.map(tab).sum::<f32>()
}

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
    // The phone's bar for the deck page open (plan 6.61): a folder shows its page's
    let deck_page = desk
        .editor
        .as_ref()
        .map(|editor| editor.folder.map_or(editor.page, |(at, _)| at))
        .unwrap_or(page);
    let bar_keys = profile.bar_keys(deck_page);
    let (pages, folder_name) = match &desk.editor {
        Some(editor) => (
            editor.pages().to_vec(),
            editor.folder_name().map(str::to_string),
        ),
        None => (profile.pages.clone(), None),
    };
    let step = desk.editor.as_ref().map(|e| e.step).unwrap_or(0);
    let keys = &pages[page].keys;
    // The phone's strip; inside a folder, only the folder's pages
    let strip: Vec<Tab> = if folder_name.is_some() {
        desk.extra = "";
        (0..pages.len()).map(Tab::Page).collect()
    } else {
        profile.tabs()
    };
    let tab = strip
        .iter()
        .position(|t| match t {
            Tab::Extra(name) => *name == desk.extra,
            Tab::Page(index) => desk.extra.is_empty() && *index == page,
            Tab::Line => false,
        })
        .unwrap_or(0);
    let tab_items: Vec<TabItem> = strip
        .iter()
        .map(|t| match t {
            Tab::Page(index) => TabItem {
                name: pages[*index].name.as_str().into(),
                kind: "page".into(),
                hidden: false,
                icon: crate::icons::tab_icon(&pages[*index].icon).into(),
            },
            Tab::Extra(name) => TabItem {
                name: tab_name(name).into(),
                kind: (*name).into(),
                hidden: profile.hide_tabs.iter().any(|h| h == name)
                    || !deck_core::modules::shows_tab(&settings, name),
                icon: tool_icon(name).into(),
            },
            Tab::Line => TabItem {
                name: SharedString::new(),
                kind: "line".into(),
                hidden: false,
                icon: SharedString::new(),
            },
        })
        .collect();
    let tiles: Vec<KeyTile> = words::tiles(keys, view)
        .into_iter()
        .map(|tile| KeyTile {
            id: tile.id.as_str().into(),
            label: tile.label.as_str().into(),
            divider: crate::words::is_divider(&tile.label),
            long: crate::words::is_long(&tile.label),
            icon: tile.icon.into(),
            state: tile.state.as_str().into(),
            tone: tile.tone.into(),
            has_color: tile.color.is_some(),
            color: colour(tile.color),
            folder: tile.folder,
            scene: tile.scene,
            hold: tile.hold,
            words: tile.words,
            has_picture: tile.picture.is_some(),
            picture: tile
                .picture
                .as_deref()
                .map(picture_image)
                .unwrap_or_default(),
            has_own_picture: tile.own_picture.as_deref().and_then(own_picture).is_some(),
            own_picture: tile
                .own_picture
                .as_deref()
                .and_then(own_picture)
                .unwrap_or_default(),
        })
        .collect();
    let key = selected.and_then(|index| keys.get(index));
    let shown_group = if desk.icon_group.is_empty() {
        crate::icon_groups::group_of(key.map(|k| k.icon.as_str()).unwrap_or_default())
    } else {
        desk.icon_group.as_str()
    };
    // The job shown: the tap's, or a long press's or two taps' (None while empty)
    let slot = desk.editor.as_ref().and_then(|e| e.slot);
    let doing = key.and_then(|key| match slot {
        None => Some(key),
        Some(slot) => key.slot(slot),
    });
    let action = doing.and_then(|key| key.steps().get(step));
    let kind = action.and_then(|action| action_type(&action.id));
    let fields: Vec<FieldItem> = match action {
        Some(action) => words::fields(action, view)
            .into_iter()
            .map(|field| FieldItem {
                name: field.name.as_str().into(),
                label: field.label.as_str().into(),
                kind: field.kind.into(),
                value: field.value.as_str().into(),
                choices: model(field.choices.iter().map(|c| c.as_str().into()).collect()),
                required: field.required,
                hint: field.hint.as_str().into(),
                error: desk
                    .field_error
                    .as_ref()
                    .filter(|(id, name, _)| {
                        key.is_some_and(|key| &key.id == id) && name == &field.name
                    })
                    .map(|(_, _, words)| words.as_str().into())
                    .unwrap_or_default(),
            })
            .collect(),
        _ => Vec::new(),
    };
    let library: Vec<LibraryItem> = if desk.library_open {
        let list = if desk.adding_step {
            editor::step_library(&desk.query, &desk.group)
        } else {
            editor::library(&desk.query, &desk.group)
        };
        // Only what the modules switched on add (plan 6.35)
        list.into_iter()
            .filter(|kind| {
                deck_core::modules::is_on(
                    &settings,
                    deck_core::modules::module_of_action(kind.id, kind.pack),
                )
            })
            .map(|kind| LibraryItem {
                id: kind.id.into(),
                label: kind.label.into(),
                group: editor::pack_name(kind.pack).into(),
                pc_only: kind.laptop_only,
                icon: crate::icons::icon(kind.icon).into(),
            })
            .collect()
    } else {
        Vec::new()
    };
    // The groups and how many actions each has (plan 6.70): all of them first, and a
    // group with nothing to pick here (Steps, while adding a step) is left out
    let in_group = |pack: &str| {
        if desk.adding_step {
            editor::step_library("", pack).len()
        } else {
            editor::library("", pack).len()
        }
    };
    let mut groups = vec![SharedString::from(ALL_GROUPS)];
    let mut group_counts = vec![in_group("") as i32];
    for (pack, name) in PACKS.iter() {
        let count = in_group(pack);
        if count > 0
            && deck_core::modules::is_on(&settings, deck_core::modules::module_of_action("", pack))
        {
            groups.push(SharedString::from(*name));
            group_counts.push(count as i32);
        }
    }
    DeckModel {
        group_counts: model(group_counts),
        query: desk.query.as_str().into(),
        decks: model(
            settings
                .profiles
                .iter()
                .map(|p| p.name.as_str().into())
                .collect(),
        ),
        deck_icons: model(
            settings
                .profiles
                .iter()
                .map(|p| crate::icons::tab_icon(&p.icon).into())
                .collect(),
        ),
        tab_icons: model(
            crate::icons::TAB_ICONS
                .iter()
                .map(|name| IconChoice {
                    name: (*name).into(),
                    path: crate::icons::icon(name).into(),
                })
                .collect(),
        ),
        deck: deck as i32,
        in_use: deck == settings.active,
        pages: model(pages.iter().map(|p| p.name.as_str().into()).collect()),
        page: page as i32,
        tab_row: tab_row_width(
            settings.profiles.iter().map(|p| p.name.as_str()),
            tab_items.iter().map(|t| t.name.as_str()),
        ),
        tabs: model(tab_items),
        tab: tab as i32,
        extra: desk.extra.into(),
        sound_count: view.sounds.iter().filter(|s| !s.hidden).count() as i32,
        has_chat: [
            &settings.chat_twitch,
            &settings.chat_youtube,
            &settings.chat_kick,
        ]
        .iter()
        .any(|c| !c.trim().is_empty()),
        keys: model(tiles),
        editing: desk.editor.is_some(),
        changed: desk.editor.as_ref().is_some_and(Editor::changed),
        can_undo: desk.editor.as_ref().is_some_and(Editor::can_undo),
        selected: selected.map(|index| index as i32).unwrap_or(-1),
        picked: model({
            let picked = desk
                .editor
                .as_ref()
                .map(|editor| editor.picked().to_vec())
                .unwrap_or_default();
            (0..keys.len()).map(|at| picked.contains(&at)).collect()
        }),
        obs_missing: {
            desk.obs_scenes = if view.obs.connected {
                view.names.scenes.clone()
            } else {
                Vec::new()
            };
            desk.editor
                .as_ref()
                .map(|editor| editor.missing_scenes(&desk.obs_scenes).len() as i32)
                .unwrap_or(0)
        },
        copied_count: desk
            .editor
            .as_ref()
            .map(|editor| editor.copied_count() as i32)
            .unwrap_or(0),
        picked_count: desk
            .editor
            .as_ref()
            .map(|editor| editor.picked().len() as i32)
            .unwrap_or(0),
        key_id: key.map(|k| k.id.as_str()).unwrap_or_default().into(),
        key_module_off: key
            .and_then(|k| words::module_off(k, &settings))
            .unwrap_or_default()
            .into(),
        key_module_id: key
            .and_then(|k| words::module_off(k, &settings))
            .and_then(|name| deck_core::modules::MODULES.iter().find(|m| m.name == name))
            .map(|module| module.id)
            .unwrap_or_default()
            .into(),
        key_label: key.map(|k| k.label.as_str()).unwrap_or_default().into(),
        key_color: key.map(|k| k.color.as_str()).unwrap_or_default().into(),
        key_icon: key.map(|k| k.icon.as_str()).unwrap_or_default().into(),
        key_icon_own: key.is_some_and(|k| deck_core::pictures::id_of(&k.icon).is_some()),
        templates: model(if desk.editor.is_some() {
            let found = found(view);
            // Starting decks first, then the ready decks for your apps (plan 9.3) by group
            let mut groups: Vec<(String, Vec<TemplateCard>)> = vec![(
                "Starting decks".into(),
                crate::templates::TEMPLATES
                    .iter()
                    .filter(|template| deck_core::modules::template_shows(&settings, template.uses))
                    .map(|template| {
                        template_card(
                            template.id,
                            template.name,
                            template.line,
                            template_icon(template.id),
                            template.preview(&found),
                            template.obs,
                        )
                    })
                    .collect(),
            )];
            for ready in crate::gallery::all()
                .into_iter()
                .filter(|ready| !ready.needs_obs() || deck_core::modules::shows(&settings, "obs"))
            {
                let icon = match crate::icons::tab_icon(&ready.deck.icon) {
                    "" => group_icon(&ready.group),
                    own => own,
                };
                let card = template_card(
                    &format!("gallery:{}", ready.id),
                    &ready.deck.name,
                    &ready.line,
                    icon,
                    ready.preview(),
                    ready.needs_obs(),
                );
                match groups.last_mut() {
                    Some((heading, cards)) if *heading == ready.group => cards.push(card),
                    _ => groups.push((ready.group.clone(), vec![card])),
                }
            }
            groups
                .into_iter()
                .filter(|(_, cards)| !cards.is_empty())
                .map(|(heading, mut cards)| {
                    // Each card's place in its group's grid, with and without the OBS decks
                    let mut no_obs = 0;
                    for (at, card) in cards.iter_mut().enumerate() {
                        card.at = at as i32;
                        card.at_no_obs = if card.obs { -1 } else { no_obs };
                        no_obs += i32::from(!card.obs);
                    }
                    TemplateGroup {
                        heading: heading.into(),
                        count: cards.len() as i32,
                        count_no_obs: no_obs,
                        cards: model(cards),
                    }
                })
                .collect()
        } else {
            Vec::new()
        }),
        icon_groups: model(
            crate::icon_groups::GROUPS
                .iter()
                .map(|(group, _)| SharedString::from(*group))
                .collect(),
        ),
        icon_group: shown_group.into(),
        icons: model(if key.is_some() && desk.editor.is_some() {
            crate::icon_groups::in_group(shown_group)
                .into_iter()
                .map(|(name, path)| IconChoice {
                    name: name.into(),
                    path: path.into(),
                })
                .collect()
        } else {
            Vec::new()
        }),
        key_action: kind.map(|k| k.label).unwrap_or_default().into(),
        key_group: kind
            .map(|k| editor::pack_name(k.pack))
            .unwrap_or_default()
            .into(),
        key_folder: key.is_some_and(|k| k.is_folder()),
        key_steps: doing.map(|k| k.steps().len() as i32).unwrap_or(0),
        slot: slot.unwrap_or_default().into(),
        slot_empty: slot.is_some() && doing.is_none(),
        can_long_press: key.is_some_and(|k| !k.is_folder() && !k.holds()),
        slots_said: key.map(words::slots_said).unwrap_or_default().into(),
        key_pc_only: kind.is_some_and(|k| k.laptop_only),
        steps: model(
            doing
                .map(|k| {
                    k.steps()
                        .iter()
                        .map(|a| editor::step_summary(a).into())
                        .collect()
                })
                .unwrap_or_default(),
        ),
        step: step as i32,
        in_folder: folder_name.is_some(),
        folder_name: folder_name.unwrap_or_default().into(),
        can_try: desk.editor.as_ref().is_some_and(|e| !e.changed())
            && deck == settings.active
            && key.is_some_and(|k| !k.is_folder()),
        found: model(desk.found.iter().map(|s| s.words.as_str().into()).collect()),
        favourites: favourites_words(view, deck == settings.active).into(),
        fields: model(fields),
        library_open: desk.library_open,
        adding: desk.adding,
        adding_step: desk.adding_step,
        library: model(library),
        groups: model(groups),
        group: if desk.group.is_empty() {
            ALL_GROUPS.into()
        } else {
            editor::pack_name(&desk.group).into()
        },
        deck_name: profile.name.as_str().into(),
        page_name: pages[page].name.as_str().into(),
        auto_live: profile.on_live,
        auto_apps: profile.apps.join(", ").into(),
        auto_day_on: model(
            (0..7u8)
                .map(|day| {
                    profile
                        .hours
                        .as_ref()
                        .is_some_and(|h| h.days.contains(&day))
                })
                .collect(),
        ),
        auto_app_list: model(profile.apps.iter().map(|app| app.as_str().into()).collect()),
        running_apps: model(
            view.running
                .iter()
                .filter(|name| {
                    !profile
                        .apps
                        .iter()
                        .any(|app| app.eq_ignore_ascii_case(name))
                })
                .map(|name| name.as_str().into())
                .collect(),
        ),
        auto_days: profile
            .hours
            .as_ref()
            .map(|h| {
                h.days
                    .iter()
                    .map(|d| {
                        let name = deck_core::deck::DAY_NAMES[*d as usize % 7];
                        name[..1].to_uppercase() + &name[1..]
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default()
            .into(),
        auto_start: profile
            .hours
            .as_ref()
            .map(|h| h.start.as_str())
            .unwrap_or_default()
            .into(),
        auto_end: profile
            .hours
            .as_ref()
            .map(|h| h.end.as_str())
            .unwrap_or_default()
            .into(),
        problems: model(desk.problems.iter().map(|p| p.as_str().into()).collect()),
        bar: model(
            bar_keys
                .iter()
                .map(|key| key.label.as_str().into())
                .collect(),
        ),
        bar_full: bar_keys.len() >= deck_core::deck::MAX_BAR_KEYS,
        bar_per_page: profile.bar_per_page,
        bar_own: profile
            .pages
            .get(deck_page)
            .is_some_and(|page| page.bar.is_some()),
        bar_page: profile
            .pages
            .get(deck_page)
            .map(|page| page.name.as_str())
            .unwrap_or_default()
            .into(),
        bar_choices: model(
            desk.editor
                .as_ref()
                .map(|editor| {
                    let mut all = editor.bar_choices();
                    all.extend(editor.bar_new_choices());
                    all
                })
                .unwrap_or_default()
                .into_iter()
                .map(|choice| BarChoiceItem {
                    id: choice.id.into(),
                    label: choice.label.into(),
                    place: choice.place.into(),
                })
                .collect(),
        ),
    }
}

/// Draw the Deck screen again after one of its own changes. `whole`: false keeps the
/// editor's fields as they are, so typing in one never loses its place.
fn redraw_deck(window: &AppWindow, whole: bool) {
    let mut next = LATEST
        .with(|latest| DESK.with(|desk| deck_model(&latest.borrow(), &mut desk.borrow_mut())));
    // The keys change in place, never as a new list: a new list remakes every key on
    // screen, and the one being dragged lost its drag and stayed stuck half-way (owner,
    // 13 Dec). OBS's state or a phone's battery redraws the deck every few seconds
    let now = window.get_deck();
    next.keys = refresh(now.keys.clone(), next.keys.iter().collect());
    if whole {
        window.set_deck(next);
    } else {
        let mut now = now;
        now.keys = next.keys;
        now.changed = next.changed;
        now.problems = next.problems;
        // The programs list is no box being typed in: a program added or taken off shows
        // at once (it stayed as it was until the panel closed), and the open programs come
        // a moment after "Comes up by itself" opens
        now.auto_app_list = next.auto_app_list;
        now.running_apps = next.running_apps;
        window.set_deck(now);
    }
}

/// Do something to the editor's working copy; a problem is shown above the keys.
fn edit(window: &AppWindow, whole: bool, change: impl FnOnce(&mut Editor) -> Result<(), String>) {
    DESK.with(|desk| {
        let mut desk = desk.borrow_mut();
        let desk = &mut *desk;
        if let Some(editor) = desk.editor.as_mut() {
            let before = editor.mark();
            let mut problems = match change(editor) {
                Ok(()) => Vec::new(),
                Err(problem) => vec![problem],
            };
            editor.keep_for_undo(before);
            problems.extend(editor.take_note());
            desk.problems = problems;
        }
    });
    redraw_deck(window, whole);
}

/// A key's box changed (plan 6.65): what is wrong goes under that box, not to the top of
/// the page, and goes as soon as it's put right.
fn edit_field(window: &AppWindow, whole: bool, name: &str, value: &str) {
    DESK.with(|desk| {
        let mut desk = desk.borrow_mut();
        let Some(editor) = desk.editor.as_mut() else {
            return;
        };
        let id = editor
            .selected()
            .map(|key| key.id.clone())
            .unwrap_or_default();
        let result = editor.set_field(name, value);
        desk.field_error = result.err().map(|words| (id, name.to_string(), words));
        desk.problems.clear();
    });
    redraw_deck(window, whole);
}

const OBS_OWN_MIC: &str = "OBS's own mic";
const NO_SCENE: &str = "No scene";

/// The mic and desktop audio as OBS names them now (or as Mic Guard last knew the mic).
/// What OBS has, for a template's keys: its scenes and the mic it names.
fn found(view: &View) -> crate::templates::Found {
    let mic = sound_sources(view).0;
    crate::templates::Found {
        scenes: if view.obs.connected {
            view.names.scenes.clone()
        } else {
            Vec::new()
        },
        mic: (!mic.is_empty()).then_some(mic),
    }
}

fn sound_sources(view: &View) -> (String, String) {
    let mic = view.state["micName"]
        .as_str()
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| view.settings.mic_guard.source.clone());
    let desktop = view.state["levels"]
        .as_array()
        .and_then(|levels| levels.iter().find(|level| level["which"] == "desktop"))
        .and_then(|level| level["name"].as_str())
        .unwrap_or_default()
        .to_string();
    (mic, desktop)
}

/// The Settings screen's model, from the settings in use and OBS's own names.
/// The Deck page's suggestion, for the deck in use only (the one the counts are for).
fn favourites_words(view: &View, in_use: bool) -> String {
    if !in_use || view.settings.suggestions_off || view.settings.profiles.is_empty() {
        return String::new();
    }
    let today = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
        .div_euclid(86_400);
    view.usage
        .suggest(view.settings.profile(), today, words::live_any(&view.state))
        .map(|found| found.why)
        .unwrap_or_default()
}

fn hidden(settings: &deck_core::deck::Settings, module: &str) -> bool {
    settings.hidden_modules.iter().any(|name| name == module)
}

/// Settings › Your setup › Modules (plan 6.35): the eight modules, Core and Safety always
/// on, each with the finer switches it holds (plan 6.9's, kept as they were).
fn module_cards(settings: &deck_core::deck::Settings) -> Vec<ModuleCard> {
    use deck_core::modules::{is_on, MODULES};
    let finer = |id: &str, name: &str, line: &str, on: bool| FinerSwitch {
        id: id.into(),
        name: name.into(),
        line: line.into(),
        on,
    };
    MODULES
        .iter()
        .map(|module| {
            let switches = match module.id {
                "safety" => vec![finer(
                    "guard",
                    "Mic Guard",
                    "Talking while muted, a silent mic",
                    settings.mic_guard.on,
                )],
                "streaming" => vec![
                    finer(
                        "obs",
                        "OBS Studio",
                        "Scenes, recording, the check",
                        settings.use_obs,
                    ),
                    finer(
                        "chat",
                        "Chat",
                        "Twitch, YouTube, Kick",
                        !hidden(settings, "chat"),
                    ),
                    finer(
                        "plan",
                        "Show plan",
                        "Your show's parts in order",
                        !hidden(settings, "plan"),
                    ),
                ],
                "work" => vec![finer(
                    "alerts",
                    "Alerts",
                    "Reminders by the clock",
                    !hidden(settings, "alerts"),
                )],
                "gaming" => vec![finer(
                    "games",
                    "Over games",
                    "Mini deck and mic light",
                    !hidden(settings, "games"),
                )],
                "everyday" => vec![finer(
                    "shortcuts",
                    "Shortcuts",
                    "Keys on this keyboard",
                    !hidden(settings, "shortcuts"),
                )],
                _ => Vec::new(),
            };
            ModuleCard {
                id: module.id.into(),
                name: module.name.into(),
                line: module.line.into(),
                icon: module_icon(module.id).into(),
                on: is_on(settings, module.id),
                locked: module.always_on,
                finer: model(switches),
            }
        })
        .collect()
}

/// One card of New deck (plan 6.29): "Zoom: mute" shows as "mute" (the card names the app); its first three keys as chips, and how many more.
fn template_card(
    id: &str,
    name: &str,
    line: &str,
    icon: &'static str,
    keys: Vec<String>,
    obs: bool,
) -> TemplateCard {
    TemplateCard {
        id: id.into(),
        name: name.into(),
        line: line.into(),
        icon: icon.into(),
        more: keys.len().saturating_sub(3) as i32,
        chips: model(
            keys.iter()
                .take(3)
                .map(|key| {
                    SharedString::from(key.split_once(": ").map_or(key.as_str(), |(_, rest)| rest))
                })
                .collect(),
        ),
        obs,
        at: 0,
        at_no_obs: 0,
    }
}

/// A starting deck's icon: its module's.
fn template_icon(id: &str) -> &'static str {
    match id {
        "streaming" => module_icon("streaming"),
        "meetings" | "work" | "presenting" => module_icon("work"),
        "editing" => module_icon("editing"),
        "gaming" => module_icon("gaming"),
        "everyday" => module_icon("everyday"),
        _ => module_icon("core"),
    }
}

/// A ready deck's icon when it has none of its own: its group's.
fn group_icon(group: &str) -> &'static str {
    match group {
        "Editing apps" => module_icon("editing"),
        "Office" => module_icon("work"),
        "Gaming" => module_icon("gaming"),
        "Streaming" => module_icon("streaming"),
        _ => module_icon("everyday"),
    }
}

/// The name a tab other than a page wears in Edit deck.
fn tab_name(name: &str) -> &'static str {
    match name {
        "sounds" => "Sounds",
        "chat" => "Chat",
        "preview" => "Preview",
        "plan" => "Plan",
        "focus" => "Focus",
        "levels" => "Levels",
        _ => "",
    }
}

/// The icon of one of the phone's tools, as the phone draws it (plan 6.25).
fn tool_icon(name: &str) -> &'static str {
    match name {
        "preview" => crate::icons::icon("eye"),
        "plan" => crate::icons::icon("list"),
        "focus" => crate::icons::icon("hourglass"),
        "levels" => crate::icons::icon("gauge"),
        _ => "",
    }
}
/// Each module's outline icon.
fn module_icon(id: &str) -> &'static str {
    match id {
        "core" => "M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z",
        "safety" => "M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z",
        "streaming" => "M5 4h14a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z M8 20h8 M12 16v4",
        "sounds" => "M11 5L6 9H2v6h4l5 4z M15.5 8.5a5 5 0 0 1 0 7 M19 5a10 10 0 0 1 0 14",
        "gaming" => "M6 11h4 M8 9v4 M15 12h.01 M18 10h.01 M17.3 5H6.7a4 4 0 0 0-3.9 3.6L2 15a3 3 0 0 0 5.2 2.1L9 15h6l1.8 2.1A3 3 0 0 0 22 15l-.8-6.4A4 4 0 0 0 17.3 5z",
        "work" => "M3 7h18v13H3z M8 7V5a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2 M3 12h18",
        "editing" => "M6 9a3 3 0 1 0 0-6 3 3 0 0 0 0 6z M6 21a3 3 0 1 0 0-6 3 3 0 0 0 0 6z M20 4L8.1 15.9 M14.5 14.5L20 20 M8.1 8.1L12 12",
        _ => "M3 7h18v10H3z M7 11h.01 M11 11h.01 M15 11h.01 M8 14h8",
    }
}

/// Where another app is, for Settings › Other streaming apps.
fn connection(settings: &deck_core::deck::Settings, name: &str) -> SharedString {
    settings
        .connections
        .get(name)
        .map_or("", String::as_str)
        .into()
}

fn settings_model(view: &View) -> SettingsModel {
    let settings = &view.settings;
    let (mic, desktop) = sound_sources(view);
    let safe = setup::safe_scene(settings);
    let mut scenes = vec![SharedString::from(NO_SCENE)];
    if let Some(safe) = &safe {
        if !view.names.scenes.contains(safe) {
            scenes.push(safe.as_str().into());
        }
    }
    scenes.extend(
        view.names
            .scenes
            .iter()
            .map(|s| SharedString::from(s.as_str())),
    );
    let guard = &settings.mic_guard;
    let mut sources = vec![SharedString::from(OBS_OWN_MIC)];
    if !guard.source.is_empty() && !view.names.sources.contains(&guard.source) {
        sources.push(guard.source.as_str().into());
    }
    sources.extend(
        view.names
            .sources
            .iter()
            .map(|s| SharedString::from(s.as_str())),
    );
    let watched: Vec<&str> = [mic.as_str(), desktop.as_str()]
        .into_iter()
        .filter(|name| !name.is_empty())
        .collect();
    let level = view.mic_level;
    let mut plan_scenes = vec![SharedString::from(NO_SCENE)];
    plan_scenes.extend(
        view.names
            .scenes
            .iter()
            .map(|s| SharedString::from(s.as_str())),
    );
    for part in &settings.plan {
        if !part.scene.is_empty() && !view.names.scenes.contains(&part.scene) {
            plan_scenes.push(part.scene.as_str().into());
        }
    }
    let plan: Vec<PlanRow> = settings
        .plan
        .iter()
        .map(|part| PlanRow {
            name: part.name.as_str().into(),
            minutes: part.minutes.to_string().into(),
            scene: part.scene.as_str().into(),
        })
        .collect();
    SettingsModel {
        plan: model(plan),
        plan_scenes: model(plan_scenes),
        name: settings.me_name.as_str().into(),
        me_color: settings.me_color.as_str().into(),
        has_picture: me_picture(settings).is_some(),
        picture: me_picture(settings).unwrap_or_default(),
        chat_twitch: settings.chat_twitch.as_str().into(),
        chat_youtube: settings.chat_youtube.as_str().into(),
        chat_kick: settings.chat_kick.as_str().into(),
        vmix_at: connection(settings, "vmix"),
        vmix_safe: connection(settings, "vmix.safe"),
        streamlabs_safe: connection(settings, "streamlabs.safe"),
        streamlabs_at: connection(settings, "streamlabs"),
        streamlabs_token: connection(settings, "streamlabs.token"),
        elgato_at: connection(settings, "elgato"),
        homeassistant_at: connection(settings, "homeassistant"),
        homeassistant_token: connection(settings, "homeassistant.token"),
        obs_words: view.obs.words.as_str().into(),
        obs_connected: view.obs.connected,
        uses_obs: settings.use_obs,
        uses: model(
            deck_core::deck::USES
                .iter()
                .map(|id| UseChoice {
                    id: (*id).into(),
                    name: deck_core::deck::use_name(id).into(),
                    on: settings.uses.iter().any(|u| u == id),
                    icon: module_icon(id).into(),
                    // "Work" stands for Work and meetings on the small card
                    line: if *id == "work" {
                        "Meetings, calls, focus and reminders".into()
                    } else {
                        deck_core::modules::module(id)
                            .map_or("", |module| module.line)
                            .into()
                    },
                })
                .collect(),
        ),
        picked_any: !settings.uses.is_empty(),
        streaming: settings.uses.iter().any(|u| u == "streaming"),
        // A safe scene to suggest, while none of OBS's scenes is picked (plan 6.71)
        safe_suggest: match &safe {
            Some(scene) if view.names.scenes.contains(scene) => SharedString::new(),
            _ => setup::suggest_safe_scene(&view.names.scenes)
                .unwrap_or_default()
                .into(),
        },
        safe_scene: safe.unwrap_or_else(|| NO_SCENE.into()).into(),
        scenes: model(scenes),
        mute_mic: !mic.is_empty() && setup::panic_mutes(settings, &mic),
        ask_first: settings.panic_ask_first,
        alert_obs: settings.alert_obs,
        start_windows: view.starts_with_windows,
        check_updates: settings.check_updates,
        app_checks: model(
            view.app_checks
                .iter()
                .map(|check| CheckRow {
                    label: check.name.as_str().into(),
                    words: check.words.as_str().into(),
                    ok: check.ok,
                })
                .collect(),
        ),
        checking_apps: view.checking_apps,
        log_keep: words::log_keep_words(settings.log_days).into(),
        update: view
            .update
            .as_deref()
            .map(|version| format!("Version {version} is ready"))
            .unwrap_or_default()
            .into(),
        alert_clips: settings.alert_clips,
        mini_deck: settings.mini_deck,
        mini_see_through: settings.mini_see_through,
        suggestions: !settings.suggestions_off,
        counted: words::counted(&view.usage).into(),
        report_on: settings.test_report,
        report_rows: model(
            view.report
                .rows()
                .into_iter()
                .map(|(label, value)| ReportRow {
                    label: label.into(),
                    value: value.into(),
                })
                .collect(),
        ),
        mic_light: crate::mic_light::words_for(&crate::mic_light::SHOW_WORDS, &settings.mic_light)
            .into(),
        mic_light_at: crate::mic_light::words_for(
            &crate::mic_light::CORNER_WORDS,
            &settings.mic_light_at,
        )
        .into(),
        countdown: words::countdown_words(settings.countdown).into(),
        effects: words::effects_words(&settings.effects).into(),
        on_close: words::close_words(&settings.on_close).into(),
        effects_note: words::effects_note(&settings.effects, pc_asks_light()).into(),
        scene_pictures: settings.scene_pictures,
        tones: settings.tones,
        reduce_motion: settings.reduce_motion,
        look: if settings.look == "system" {
            "System".into()
        } else {
            crate::looks::look(&settings.look).name.into()
        },
        glow: settings.glow,
        accent: crate::looks::accent_for(
            &settings.accent,
            settings.accent_hue,
            settings.accent_light,
        )
        .0
        .name
        .into(),
        contrast: crate::looks::contrast_words(&settings.contrast).into(),
        key_style: crate::looks::key_style_words(&settings.key_style).into(),
        look_on_phones: settings.look_on_phones,
        windows_bar: settings.windows_bar,
        // System first (plan 4.20), then AMOLED, Light and Dark (owner, 11 Dec)
        look_cards: model({
            let rgb = |c: crate::looks::Rgb| slint::Color::from_argb_encoded(0xFF00_0000 | c);
            std::iter::once("system")
                .chain(crate::looks::SHOWN_LOOKS)
                .map(|id| {
                    let look = crate::looks::resolve(id, false);
                    LookCard {
                        name: if id == "system" {
                            "System".into()
                        } else {
                            look.name.into()
                        },
                        system: id == "system",
                        bg: rgb(look.bg),
                        side: rgb(look.sidebar.0),
                        card: rgb(look.card.0),
                        text: rgb(look.text),
                        muted: rgb(look.text_2),
                    }
                })
                .collect()
        }),
        accent_dots: model(
            crate::looks::ACCENTS
                .iter()
                .map(|accent| AccentDot {
                    name: accent.name.into(),
                    tint: slint::Color::from_argb_encoded(0xFF00_0000 | accent.accent),
                })
                .collect(),
        ),
        ready_pictures: model(
            deck_core::pictures::READY_MADE
                .iter()
                .map(|(id, name, _)| ReadyPicture {
                    id: (*id).into(),
                    name: (*name).into(),
                    path: deck_core::pictures::ready_made_path(id)
                        .unwrap_or_default()
                        .into(),
                })
                .collect(),
        ),
        me_tint: slint::Color::from_argb_encoded(
            0xFF00_0000
                | crate::looks::accent_for(
                    &settings.accent,
                    settings.accent_hue,
                    settings.accent_light,
                )
                .0
                .accent,
        ),
        text_size: i32::from(settings.text_size),
        modules: model(module_cards(settings)),
        show_obs: settings.use_obs,
        show_streaming: deck_core::modules::is_on(settings, "streaming"),
        show_sounds: deck_core::modules::is_on(settings, "sounds"),
        show_guard: settings.mic_guard.on,
        show_chat: deck_core::modules::shows(settings, "chat"),
        show_plan: deck_core::modules::shows(settings, "obs")
            && deck_core::modules::shows(settings, "plan"),
        show_alerts: deck_core::modules::shows(settings, "alerts"),
        show_games: deck_core::modules::shows(settings, "games"),
        show_shortcuts: deck_core::modules::shows(settings, "shortcuts"),
        accent_hue: f32::from(settings.accent_hue),
        guard_note: if crate::looks::accent_for(
            &settings.accent,
            settings.accent_hue,
            settings.accent_light,
        )
        .1
        {
            "Made a little darker so white words on it stay readable"
        } else {
            "White words on it are readable"
        }
        .into(),
        own_colours: model(
            (0..9)
                .map(|i| {
                    slint::Color::from_argb_encoded(
                        0xFF00_0000
                            | crate::looks::own_accent(175.0 + f64::from(i) * 20.0)
                                .0
                                .accent,
                    )
                })
                .collect(),
        ),
        own_hex: format!(
            "#{:06X}",
            crate::looks::own_accent_at(f64::from(settings.accent_hue), settings.accent_light)
                .0
                .accent
        )
        .into(),
        own_grid: model(
            (0..6)
                .flat_map(|row| {
                    (0..9).map(move |column| {
                        let hue = 175 + column * 20;
                        let light = crate::looks::own_shades(f64::from(hue))[row];
                        OwnCell {
                            colour: slint::Color::from_argb_encoded(
                                0xFF00_0000
                                    | crate::looks::own_accent_at(f64::from(hue), light).0.accent,
                            ),
                            hue,
                            light: i32::from(light),
                        }
                    })
                })
                .collect(),
        ),
        accent_light: i32::from(settings.accent_light),
        looks: model(
            crate::looks::LOOKS
                .iter()
                .map(|look| look.name.into())
                .collect(),
        ),
        accents: model(
            crate::looks::ACCENTS
                .iter()
                .map(|accent| accent.name.into())
                .chain(std::iter::once("Your own".into()))
                .collect(),
        ),
        hotkeys: model(
            crate::shortcuts::ALL
                .iter()
                .map(|(keys, what, place)| HotkeyRow {
                    keys: (*keys).into(),
                    what: (*what).into(),
                    place: (*place).into(),
                })
                .collect(),
        ),
        mic: mic.as_str().into(),
        mute_desktop: !desktop.is_empty() && setup::panic_mutes(settings, &desktop),
        desktop: desktop.as_str().into(),
        other_steps: model(panic_list(settings, &watched, !desktop.is_empty())),
        panic_after: setup::other_panic_steps(settings, &watched)
            .iter()
            .filter(|(index, _)| !panic_at_once(settings, *index))
            .count() as i32,
        panic_kinds: model(setup::panic_kinds().into_iter().map(Into::into).collect()),
        panic_kind_needs: model(
            setup::panic_kind_needs()
                .into_iter()
                .map(Into::into)
                .collect(),
        ),
        guard_on: guard.on,
        guard_source: if guard.source.is_empty() {
            OBS_OWN_MIC.into()
        } else {
            guard.source.as_str().into()
        },
        sources: model(sources),
        silent: setup::minutes_words(guard.silent_minutes).into(),
        silent_choices: model(
            setup::SILENT_MINUTES
                .iter()
                .map(|m| setup::minutes_words(*m).into())
                .collect(),
        ),
        talk: setup::seconds_words(guard.talk_seconds).into(),
        talk_choices: model(
            setup::TALK_SECONDS
                .iter()
                .map(|s| setup::seconds_words(*s).into())
                .collect(),
        ),
        threshold: setup::threshold_share(settings) as f32,
        level: level.map(setup::level_share).unwrap_or(0.0) as f32,
        level_shown: level.is_some(),
        hears: level.is_some_and(|db| db >= guard.threshold_db),
        file: FILE.with(|file| file.borrow().clone()).into(),
        panel: PANEL.with(|panel| panel.borrow().clone()).into(),
        phones: view.phones.len() as i32,
        incoming: model(INCOMING.with(|incoming| {
            incoming
                .borrow()
                .as_ref()
                .map(|incoming| incoming.summary.iter().map(|line| line.into()).collect())
                .unwrap_or_default()
        })),
        incoming_check: model(INCOMING.with(|incoming| {
            incoming
                .borrow()
                .as_ref()
                .map(|incoming| incoming.to_check.iter().map(|line| line.into()).collect())
                .unwrap_or_default()
        })),
        backups: model(BACKUPS.with(|backups| {
            backups
                .borrow()
                .iter()
                .map(|backup| {
                    let kind = if backup.auto { "Automatic" } else { "Yours" };
                    format!("{} · {kind}", backup.when).into()
                })
                .collect()
        })),
    }
}

/// Change one setting on a copy of the settings in use, and save it at once.
fn change_setting(
    engine: &Engine,
    change: impl FnOnce(&mut deck_core::deck::Settings) -> Result<(), String>,
) {
    let mut settings = LATEST.with(|latest| (*latest.borrow().settings).clone());
    let saved = change(&mut settings).and_then(|()| engine.save_settings(settings));
    if let Err(problem) = saved {
        engine.tell(false, problem);
    }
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
    Ok(window)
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
    window.set_home(home_shown);
}

/// Draw the next view whole, whatever its revision: for a view changed by hand.
pub fn draw_whole() {
    DRAWN.with(|drawn| drawn.set(None));
}

/// Rows drawn again in place: only the rows that changed are drawn again, and the list
/// itself stays, so nothing around it is laid out anew (plan 6.39).
fn rows<T: Clone + PartialEq + 'static>(old: ModelRc<T>, new: Vec<T>) -> ModelRc<T> {
    if let Some(list) = old.as_any().downcast_ref::<VecModel<T>>() {
        if list.row_count() == new.len() {
            for (at, row) in new.into_iter().enumerate() {
                if list.row_data(at).as_ref() != Some(&row) {
                    list.set_row_data(at, row);
                }
            }
        } else {
            list.set_vec(new);
        }
        return old;
    }
    model(new)
}

/// Home's live figures and the mic's level, the rest of Home as it was.
fn show_figures(window: &AppWindow, view: &View) {
    let words = words::home(view, Local::now());
    if let Some(on_air) = words.stats.first() {
        window.set_clock(on_air.value.as_str().into());
    }
    let fresh = home_model(&words);
    let mut home = window.get_home();
    home.stats = rows(home.stats, fresh.stats.iter().collect());
    home.rings = rows(home.rings, fresh.rings.iter().collect());
    let level = view.mic_level;
    home.level = level.map(setup::level_share).unwrap_or(0.0) as f32;
    home.level_shown = level.is_some() && view.settings.mic_guard.on;
    home.hears = level.is_some_and(|db| db >= view.settings.mic_guard.threshold_db);
    window.set_home(home);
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
    window.set_mode(words::mode(view).into());
    window.set_phones(refresh(
        window.get_phones(),
        words::phones(view, Local::now())
            .iter()
            .map(|phone| PhoneItem {
                id: phone.id.as_str().into(),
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
    window.set_problem(view.problem.clone().unwrap_or_default().into());
    window.set_first_run(!view.settings.welcomed);
    // First-time tips (plan 6.73): none in first run or while live
    window.set_page_tips(model(
        crate::tips::unseen(
            &view.settings.seen_tips,
            view.settings.welcomed,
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
        let found = found(view);
        window.set_starting_decks(model(
            crate::templates::for_uses(&view.settings.uses)
                .into_iter()
                .filter(|template| template.id != "blank")
                .map(|template| {
                    template_card(
                        template.id,
                        template.name,
                        template.line,
                        template_icon(template.id),
                        template.preview(&found),
                        template.obs,
                    )
                })
                .collect(),
        ));
        // A deck counts as picked once it has keys
        let deck = view.settings.profile();
        let filled = deck.pages.iter().any(|page| !page.keys.is_empty());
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
    window.set_settings(settings_model(view));
    window.set_countdown(view.settings.countdown as i32);
    window.global::<Theme>().set_light(words::effects_light(
        &view.settings.effects,
        pc_asks_light(),
    ));
    window
        .global::<Theme>()
        .set_still(view.settings.reduce_motion);
    paint(&window.global::<Theme>(), &view.settings);
    let mut sounds = sounds_model(view);
    window.set_panel_sounds(model(sounds.rows.iter().take(8).collect()));
    // The rows change in place: a new list remade the name box being typed in, and the
    // name jumped back to the old one mid-word (owner, 13 Dec)
    sounds.rows = refresh(window.get_sounds().rows, sounds.rows.iter().collect());
    window.set_sounds(sounds);
    show_after(window, view);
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
            Ok(())
        });
    });
    window.on_first_run_done(move || {
        change_setting(&doing, |settings| {
            settings.welcomed = true;
            Ok(())
        });
    });
    let doing = engine.clone();
    window.on_pick_starting_deck(move |id| {
        let found = LATEST.with(|latest| found(&latest.borrow()));
        if let Err(problem) = doing.pick_starting_deck(&id, &found) {
            doing.tell(false, problem);
        }
    });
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
    connect_deck(window, engine);
    connect_help(window, engine);
    connect_sounds(window, engine);
    connect_after(window, engine);
    connect_routines(window, engine);
    connect_settings(window, engine);
}

thread_local! {
    /// The mic's level is read while (Home, Settings) shows it.
    static LEVEL_ON: RefCell<(bool, bool)> = const { RefCell::new((true, false)) };
    /// After the stream's words last drawn: the page is drawn again only when they
    /// change, so a mark being renamed keeps its box.
    static AFTER_SHOWN: RefCell<Option<words::AfterWords>> = const { RefCell::new(None) };
}

fn show_after(window: &AppWindow, view: &View) {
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

fn moment_rows(rows: &[words::MomentWords]) -> Vec<MomentRow> {
    rows.iter()
        .map(|m| MomentRow {
            time: m.time.as_str().into(),
            name: m.name.as_str().into(),
        })
        .collect()
}

fn connect_after(window: &AppWindow, engine: &Engine) {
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

/// The Settings screen's switches and boxes: each change saves at once.
fn sounds_model(view: &View) -> SoundsModel {
    let rows: Vec<SoundRow> = view
        .sounds
        .iter()
        .map(|sound| SoundRow {
            id: sound.id.as_str().into(),
            name: sound.name.as_str().into(),
            volume: sound.volume as i32,
            group: sound.group.as_str().into(),
            shown: !sound.hidden,
            fade: sound.fade,
            start: seconds(sound.start_ms).into(),
            length: match sound.plays_for_ms() {
                Some(ms) => format!("{} s", seconds(ms)),
                None => "Whole sound".into(),
            }
            .into(),
        })
        .collect();
    SoundsModel {
        rows: ModelRc::new(VecModel::from(rows)),
        master: view.sounds_master as i32,
        both: view.sounds_both,
        pads: view.sounds_pads,
        duck: view.sounds_duck,
        can_add: cfg!(windows),
        r#where: if view.settings.sounds_on_laptop || !view.obs.connected {
            "They play on this PC's speakers"
        } else {
            "They play into OBS, so viewers hear them"
        }
        .into(),
    }
}

/// Milliseconds as seconds with one decimal: "1.5".
fn seconds(ms: u64) -> String {
    format!("{}.{}", ms / 1000, ms % 1000 / 100)
}

fn connect_sounds(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_sound_add(move || {
        // Windows' own file picker; the app never looks through folders by itself
        #[cfg(windows)]
        if let Some(file) = rfd::FileDialog::new()
            .add_filter("Sounds", &deck_core::sounds::KINDS)
            .pick_file()
        {
            match doing.add_sound(&file) {
                Ok(name) => doing.tell(true, format!("Added {name}")),
                Err(problem) => doing.tell(false, problem),
            }
        }
        #[cfg(not(windows))]
        let _ = &doing;
    });
    let doing = engine.clone();
    window.on_sound_play(move |id| doing.play_sound(&id));
    let doing = engine.clone();
    window.on_sound_stop(move || doing.stop_sound());
    let doing = engine.clone();
    window.on_sound_volume(move |id, step| doing.change_sound_volume(&id, step as i64));
    let doing = engine.clone();
    window.on_sound_master(move |step| doing.change_sounds_master(step as i64));
    let doing = engine.clone();
    window.on_sound_rename(move |id, name| {
        if let Err(problem) = doing.rename_sound(&id, &name) {
            doing.tell(false, problem);
        }
    });
    let doing = engine.clone();
    window.on_sound_remove(move |id| doing.remove_sound(&id));
    let doing = engine.clone();
    window.on_sound_move(move |id, to| {
        if let Ok(to) = usize::try_from(to) {
            doing.move_sound(&id, to);
        }
    });
    let doing = engine.clone();
    window.on_sound_group(move |id, group| doing.set_sound_group(&id, &group));
    let doing = engine.clone();
    window.on_sound_shown(move |id, shown| doing.set_sound_hidden(&id, !shown));
    let doing = engine.clone();
    window.on_sound_start(move |id, step| doing.change_sound_start(&id, step as i64));
    let doing = engine.clone();
    window.on_sound_length(move |id, step| doing.change_sound_length(&id, step as i64));
    let doing = engine.clone();
    window.on_sounds_both(move |both| doing.set_sounds_both(both));
    let doing = engine.clone();
    window.on_sounds_pads(move |pads| doing.set_sounds_pads(pads));
    let doing = engine.clone();
    window.on_sound_fade(move |id, fade| doing.set_sound_fade(&id, fade));
    let doing = engine.clone();
    window.on_sounds_duck(move |duck| doing.set_sounds_duck(duck));
}

fn connect_settings(window: &AppWindow, engine: &Engine) {
    PICTURES.with(|pictures| pictures.borrow_mut().0 = engine.folder().to_path_buf());
    let file = engine.folder().join(deck_core::store::DECK_FILE);
    FILE.with(|shown| *shown.borrow_mut() = file.display().to_string());
    let panel = crate::panel::key_in(engine.folder())
        .map(|key| key.address(crate::panel::PORT))
        .unwrap_or_default();
    PANEL.with(|shown| *shown.borrow_mut() = panel);
    connect_deck_files(window, engine);
    let doing = engine.clone();
    let weak = window.as_weak();
    window.on_settings_shown(move |shown| {
        if shown {
            doing.fetch_names(); // OBS's scenes and sources, for the choices
            read_backups(&doing);
            if let Some(window) = weak.upgrade() {
                redraw_settings(&window);
            }
        }
        LEVEL_ON.with(|on| on.borrow_mut().1 = shown);
        doing.watch_level(LEVEL_ON.with(|on| on.borrow().0 || on.borrow().1));
    });
    let doing = engine.clone();
    window.on_home_shown(move |shown| {
        // Home shows the level only while Mic Guard is on: OBS sends its meter then anyway
        let shown = shown && doing.snapshot().settings.mic_guard.on;
        LEVEL_ON.with(|on| on.borrow_mut().0 = shown);
        doing.watch_level(LEVEL_ON.with(|on| on.borrow().0 || on.borrow().1));
    });
    // Home is the first page: its mic level is read from the start, with Mic Guard on
    if engine.snapshot().settings.mic_guard.on {
        engine.watch_level(true);
    } else {
        LEVEL_ON.with(|on| on.borrow_mut().0 = false);
    }
    let doing = engine.clone();
    window.on_set_name(move |name| {
        change_setting(&doing, |s| setup::set_name(s, &name));
        doing.tell(true, "Name saved");
    });
    let doing = engine.clone();
    window.on_set_me_color(move |color| change_setting(&doing, |s| setup::set_me_color(s, &color)));
    let doing = engine.clone();
    window.on_pick_picture(move || {
        #[cfg(windows)]
        if let Some(file) = rfd::FileDialog::new()
            .add_filter("Pictures", &["png", "jpg", "jpeg"])
            .pick_file()
        {
            match doing.add_picture(&file) {
                Ok(icon) => {
                    change_setting(&doing, |s| setup::set_me_picture(s, &icon));
                    doing.tell(true, "Picture saved");
                }
                Err(problem) => doing.tell(false, problem),
            }
        }
        #[cfg(not(windows))]
        let _ = &doing;
    });
    let doing = engine.clone();
    window.on_pick_ready(move |id| match doing.ready_picture(&id) {
        Ok(icon) => {
            change_setting(&doing, |s| setup::set_me_picture(s, &icon));
            doing.tell(true, "Picture saved");
        }
        Err(problem) => doing.tell(false, problem),
    });
    let doing = engine.clone();
    window.on_remove_picture(move || {
        change_setting(&doing, |s| setup::set_me_picture(s, ""));
        doing.tell(true, "Picture removed");
    });
    let doing = engine.clone();
    window.on_set_connection(move |name, text| {
        change_setting(&doing, |s| setup::set_connection(s, &name, &text));
    });
    let doing = engine.clone();
    window.on_check_apps(move || doing.check_apps());
    let doing = engine.clone();
    window.on_set_chat(move |site, text| {
        change_setting(&doing, |s| setup::set_chat(s, &site, &text));
    });
    let doing = engine.clone();
    window.on_toggle_use(move |id| {
        change_setting(&doing, |s| {
            deck_core::deck::toggle_use(s, &id);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_use_obs(move |on| {
        change_setting(&doing, |s| {
            s.use_obs = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_look_for_obs(move || doing.look_for_obs());
    let doing = engine.clone();
    window.on_set_password(move |password| {
        if password.trim().is_empty() {
            return;
        }
        match doing.set_obs_password(&password) {
            Ok(()) => doing.tell(true, "Trying OBS with that password"),
            Err(error) => doing.tell(false, format!("Couldn't keep the password: {error}")),
        }
    });
    let doing = engine.clone();
    window.on_set_safe_scene(move |scene| {
        let scene = (scene.as_str() != NO_SCENE).then_some(scene.to_string());
        change_setting(&doing, |s| {
            setup::set_safe_scene(s, scene.as_deref());
            Ok(())
        })
    });
    let weak = window.as_weak();
    window.on_palette_find(move |typed| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let found = LATEST.with(|latest| {
            PICKED.with(|picked| crate::palette::find(&latest.borrow(), &typed, &picked.borrow()))
        });
        window.set_palette_items(model(
            found
                .into_iter()
                .map(|item| PaletteItem {
                    label: item.label.into(),
                    kind: item.kind.into(),
                    id: item.id.into(),
                })
                .collect(),
        ));
    });
    let doing = engine.clone();
    window.on_palette_run(move |id| {
        let id = id.as_str();
        PICKED.with(|picked| crate::palette::remember(&mut picked.borrow_mut(), id));
        if id == "panic" {
            doing.panic();
        } else if id == "undo" {
            doing.undo();
        } else if let Some(name) = id.strip_prefix("deck:") {
            doing.use_deck(name);
        } else if let Some(key) = id.strip_prefix("key:") {
            doing.press(key);
        } else if let Some(key) = id.strip_prefix("snippet:") {
            doing.copy_snippet(key);
        } else if let Some(scene) = id.strip_prefix("scene:") {
            doing.show_scene(scene);
        } else if let Some(sound) = id.strip_prefix("sound:") {
            doing.play_sound(sound);
        } else if let Some(routine) = id.strip_prefix("routine:") {
            doing.run_routine(routine, crate::engine::routines_words::TRIED);
        }
    });
    let doing = engine.clone();
    window.on_set_look(move |name| {
        change_setting(&doing, |s| {
            s.look = crate::looks::look_id(&name).to_string();
            // A look made as a set brings its own accent
            if let Some(accent) = crate::looks::look(&s.look).accent {
                s.accent = accent.to_string();
            }
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_accent(move |name| {
        change_setting(&doing, |s| {
            s.accent = crate::looks::accent_id(&name).to_string();
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_scene_pictures(move |on| {
        change_setting(&doing, |s| {
            s.scene_pictures = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_tones(move |on| {
        change_setting(&doing, |s| {
            s.tones = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_reduce_motion(move |on| {
        change_setting(&doing, |s| {
            s.reduce_motion = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_glow(move |on| {
        change_setting(&doing, |s| {
            s.glow = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_look_on_phones(move |on| {
        change_setting(&doing, |s| {
            s.look_on_phones = on;
            Ok(())
        })
    });
    // The window's own buttons in the top bar (plan 6.6): the same as Windows' own
    let shown = window.as_weak();
    window.on_minimize_window(move || {
        if let Some(window) = shown.upgrade() {
            window.window().set_minimized(true);
        }
    });
    let shown = window.as_weak();
    window.on_toggle_maximize(move || {
        if let Some(window) = shown.upgrade() {
            let now = window.window().is_maximized();
            window.window().set_maximized(!now);
            window.set_maximized(!now);
        }
    });
    let shown = window.as_weak();
    window.on_window_resized(move || {
        if let Some(window) = shown.upgrade() {
            window.set_maximized(window.window().is_maximized());
        }
    });
    // Close asks the same as Windows' close: keep running in the tray, or quit (module 69)
    let shown = window.as_weak();
    window.on_close_window(move || {
        if let Some(window) = shown.upgrade() {
            window
                .window()
                .dispatch_event(slint::platform::WindowEvent::CloseRequested);
        }
    });
    let shown = window.as_weak();
    window.on_drag_window(move || {
        use slint::winit_030::WinitWindowAccessor;
        if let Some(window) = shown.upgrade() {
            window.window().with_winit_window(|winit| {
                let _ = winit.drag_window();
            });
        }
    });
    let doing = engine.clone();
    window.on_set_text_size(move |size| {
        change_setting(&doing, |s| {
            let size = u16::try_from(size).unwrap_or(100);
            if deck_core::deck::TEXT_SIZES.contains(&size) {
                s.text_size = size;
            }
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_module(move |module, on| {
        change_setting(&doing, |s| {
            let module = module.to_string();
            s.hidden_modules.retain(|name| *name != module);
            if !on && deck_core::deck::MODULES.contains(&module.as_str()) {
                s.hidden_modules.push(module);
            }
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_turn_module(move |module, on| {
        change_setting(&doing, |s| {
            let module = module.to_string();
            s.modules_off.retain(|name| *name != module);
            if !on {
                s.modules_off.push(module);
            }
            s.modules_off = deck_core::modules::clean_off(&s.modules_off);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_windows_bar(move |on| {
        change_setting(&doing, |s| {
            s.windows_bar = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_deck_panel(move |name, on| {
        change_setting(&doing, |s| {
            let name = name.to_string();
            s.deck_panels.retain(|shown| *shown != name);
            if on && deck_core::deck::DECK_PANELS.contains(&name.as_str()) {
                s.deck_panels.push(name);
            }
            // In the page's order, whatever order they were picked in
            s.deck_panels.sort_by_key(|shown| {
                deck_core::deck::DECK_PANELS
                    .iter()
                    .position(|panel| panel == shown)
            });
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_panels_below(move |below| {
        change_setting(&doing, |s| {
            s.panels_below = below;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_toggle_fold(move || {
        change_setting(&doing, |s| {
            s.sidebar_folded = !s.sidebar_folded;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_key_style(move |words| {
        change_setting(&doing, |s| {
            s.key_style = crate::looks::key_style_level(&words).to_string();
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_contrast(move |words| {
        change_setting(&doing, |s| {
            s.contrast = crate::looks::contrast_level(&words).to_string();
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_accent_hue(move |hue| {
        let hue = hue.round().clamp(175.0, 335.0) as u16;
        change_setting(&doing, |s| {
            s.accent_hue = hue;
            s.accent_light = 0;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_accent_shade(move |hue, light| {
        change_setting(&doing, |s| {
            s.accent_hue = u16::try_from(hue.clamp(175, 335)).unwrap_or(260);
            s.accent_light = u8::try_from(light.clamp(10, 80)).unwrap_or(0);
            Ok(())
        });
    });
    let doing = engine.clone();
    window.on_set_accent_hex(move |text| {
        let Some((hue, moved)) = crate::looks::hue_from_hex(&text) else {
            doing.tell(
                false,
                "That isn't a colour code. Type six letters and numbers, like #3B82F6",
            );
            return;
        };
        change_setting(&doing, |s| {
            s.accent_hue = hue;
            s.accent_light = 0;
            Ok(())
        });
        if moved {
            doing.tell(
                true,
                "Red and green are kept for live and on, so this is the nearest colour",
            );
        }
    });
    let doing = engine.clone();
    window.on_set_effects(move |words| {
        change_setting(&doing, |s| {
            s.effects = words::effects_choice(&words).to_string();
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_countdown(move |words| {
        change_setting(&doing, |s| {
            s.countdown = words::countdown_seconds(&words);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_on_close(move |words| {
        change_setting(&doing, |s| {
            s.on_close = words::close_choice(&words).to_string();
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_alert_obs(move |on| {
        change_setting(&doing, |s| {
            s.alert_obs = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_start_windows(move |on| doing.set_start_with_windows(on));
    let doing = engine.clone();
    window.on_set_check_updates(move |on| {
        change_setting(&doing, |s| {
            s.check_updates = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_open_download(move || doing.open_download());
    let doing = engine.clone();
    window.on_set_log_keep(move |words| {
        if let Err(problem) = doing.set_log_days(words::log_keep_days(&words)) {
            doing.tell(false, problem);
        }
    });
    let doing = engine.clone();
    window.on_set_alert_clips(move |on| {
        change_setting(&doing, |s| {
            s.alert_clips = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_mini_deck(move |on| {
        change_setting(&doing, |s| {
            s.mini_deck = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_suggestions(move |on| {
        change_setting(&doing, |s| {
            s.suggestions_off = !on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_forget_counts(move || doing.forget_counts());
    let doing = engine.clone();
    window.on_set_test_report(move |on| {
        change_setting(&doing, |s| {
            s.test_report = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_copy_report(move || doing.copy_report());
    let doing = engine.clone();
    window.on_clear_report(move || doing.clear_report());
    let doing = engine.clone();
    window.on_favourites_move(move || doing.move_favourites());
    let doing = engine.clone();
    window.on_favourites_not_now(move || doing.favourites_not_now());
    let doing = engine.clone();
    window.on_set_mini_see_through(move |on| {
        change_setting(&doing, |s| {
            s.mini_see_through = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_mic_light(move |words| {
        change_setting(&doing, |s| {
            s.mic_light = crate::mic_light::id_for(&crate::mic_light::SHOW_WORDS, &words).into();
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_mic_light_at(move |words| {
        change_setting(&doing, |s| {
            s.mic_light_at =
                crate::mic_light::id_for(&crate::mic_light::CORNER_WORDS, &words).into();
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_ask_first(move |on| {
        change_setting(&doing, |s| {
            s.panic_ask_first = on;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_mute_mic(move |on| {
        let (mic, _) = LATEST.with(|latest| sound_sources(&latest.borrow()));
        let mic = if mic.is_empty() {
            "Mic/Aux".to_string()
        } else {
            mic
        };
        change_setting(&doing, |s| {
            setup::set_panic_mute(s, &mic, on);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_set_mute_desktop(move |on| {
        let (_, desktop) = LATEST.with(|latest| sound_sources(&latest.borrow()));
        change_setting(&doing, |s| {
            setup::set_panic_mute(s, &desktop, on);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_add_panic_step(move |kind, value| {
        change_setting(&doing, |s| setup::add_panic_step(s, &kind, &value))
    });
    let doing = engine.clone();
    window.on_move_panic_step(move |index, other| {
        change_setting(&doing, |s| {
            setup::swap_panic_steps(s, index as usize, other as usize);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_remove_step(move |index| {
        change_setting(&doing, |s| {
            setup::remove_panic_step(s, index as usize);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_plan_add(move || change_setting(&doing, |s| deck_core::plan::add_part(&mut s.plan)));
    let doing = engine.clone();
    window.on_plan_template(move |name| {
        let scenes = doing.snapshot().names.scenes;
        change_setting(&doing, |s| {
            s.plan = deck_core::plan::from_template(&name, &scenes)
                .ok_or("That plan isn't one we have")?;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_plan_remove(move |index| {
        change_setting(&doing, |s| {
            if (index as usize) < s.plan.len() {
                s.plan.remove(index as usize);
            }
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_plan_change(move |index, field, value| {
        change_setting(&doing, |s| {
            deck_core::plan::change_part(&mut s.plan, index as usize, &field, &value)
        })
    });
    let doing = engine.clone();
    window.on_guard_on(move |on| {
        change_setting(&doing, |s| {
            setup::set_guard_on(s, on);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_guard_source(move |source| {
        let source = if source.as_str() == OBS_OWN_MIC {
            String::new()
        } else {
            source.to_string()
        };
        change_setting(&doing, |s| {
            setup::set_guard_source(s, &source);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_silent(move |words| {
        let minutes = setup::SILENT_MINUTES
            .iter()
            .copied()
            .find(|m| setup::minutes_words(*m) == words.as_str());
        if let Some(minutes) = minutes {
            change_setting(&doing, |s| setup::set_silent_minutes(s, minutes));
        }
    });
    let doing = engine.clone();
    window.on_talk(move |words| {
        let seconds = setup::TALK_SECONDS
            .iter()
            .copied()
            .find(|s| setup::seconds_words(*s) == words.as_str());
        if let Some(seconds) = seconds {
            change_setting(&doing, |s| setup::set_talk_seconds(s, seconds));
        }
    });
    let doing = engine.clone();
    window.on_threshold(move |share| {
        change_setting(&doing, |s| {
            setup::set_threshold(s, share as f64);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_forget_phones(move || {
        let gone = doing.forget_all_phones();
        doing.tell(
            true,
            if gone == 1 {
                "1 phone removed".to_string()
            } else {
                format!("{gone} phones removed")
            },
        );
    });
    let doing = engine.clone();
    window.on_start_over(move || match doing.start_over() {
        Ok(()) => doing.tell(true, "Started over: a fresh deck, and no phones"),
        Err(problem) => doing.tell(false, problem),
    });
}

/// Settings' decks in files and backups. Windows' own file pickers choose every file;
/// the app never looks through folders by itself.
fn connect_deck_files(window: &AppWindow, engine: &Engine) {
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
            .add_filter("Decks", &["json"])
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
fn safe_file_name(name: &str) -> String {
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
fn panic_at_once(settings: &deck_core::deck::Settings, index: usize) -> bool {
    settings
        .panic
        .get(index)
        .is_some_and(|step| deck_core::actions::panic_runs_at_once(&step.id))
}

/// Panic's added steps, numbered the way they run: after the fixed rows (safe scene, mic
/// and, when there is one, desktop sound), the ones at once, then the ones one by one.
fn panic_list(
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

fn save_deck(window: &AppWindow, doing: &Engine, keep_editing: bool) {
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

/// Help (plan 6.66): the ? beside the page's name, or F1, opens the page's help; "More on
/// the website" opens its guide in the browser.
fn connect_help(window: &AppWindow, engine: &Engine) {
    let weak = window.as_weak();
    window.on_open_help(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let editing = DESK.with(|desk| desk.borrow().editor.is_some());
        let topic = crate::help::topic(window.get_page().as_str(), editing);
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
    window.on_open_site(move |what| {
        let page = match what.as_str() {
            "guide" => "guide.html",
            "new" => "#new",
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
            let topic = crate::help::topic(window.get_page().as_str(), editing);
            doing.open_guide(crate::help::guide_url(topic));
        }
    });
}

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
            desk.extra = "";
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
                desk.icon_group.clear(); // the icons open on this key's own group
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
        doing.fetch_apps(); // the Start menu's apps, for app keys
        if let Some(window) = weak.upgrade() {
            redraw_deck(&window, true);
        }
    });
    // Normal view (owner, 11 Dec): a click opens that key in Edit deck, never presses it
    let weak = window.as_weak();
    window.on_key_open(move |index| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        window.invoke_edit_deck();
        DESK.with(|desk| {
            if let Some(editor) = desk.borrow_mut().editor.as_mut() {
                editor.select(Some(index as usize));
            }
        });
        redraw_deck(&window, true);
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
        if let Some(window) = weak.upgrade() {
            save_deck(&window, &doing, false);
        }
    });
    // Save in the key panel (plan 6.63): the same save, and Edit deck stays open
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_save_key(move || {
        if let Some(window) = weak.upgrade() {
            save_deck(&window, &doing, true);
        }
    });
    // Cancel in the key panel: the deck as it was when the panel opened (a new key goes),
    // and the panel closes
    window.on_cancel_key(on(|window| {
        DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            if let Some(editor) = desk.editor.as_mut() {
                editor.revert_key();
                editor.select(None);
            }
            desk.library_open = false;
            desk.problems.clear();
        });
        redraw_deck(window, true);
    }));
    window.on_add_key(on(|window| {
        DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            desk.library_open = true;
            desk.adding = true;
            desk.adding_step = false;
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
            desk.adding_step = false;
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
        let (adding, adding_step) = DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            desk.library_open = false;
            (desk.adding, desk.adding_step)
        });
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| {
                if adding {
                    editor.add_key(&id)
                } else if adding_step {
                    editor.add_step(&id)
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
    window.on_key_step_pick(move |index| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| {
                editor.select_step(index as usize);
                Ok(())
            });
        }
    });
    window.on_key_step_add(on(|window| {
        DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            desk.library_open = true;
            desk.adding = false;
            desk.adding_step = true;
            desk.query.clear();
            desk.group.clear();
        });
        redraw_deck(window, true);
    }));
    window.on_key_step_drop(on(|window| edit(window, true, Editor::remove_step)));
    let weak = window.as_weak();
    window.on_key_step_shift(move |by| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.move_step(by as isize));
        }
    });
    window.on_key_folder_make(on(|window| edit(window, true, Editor::make_folder)));
    window.on_key_pin(on(|window| edit(window, true, Editor::pin)));
    let weak = window.as_weak();
    window.on_bar_link(move |id| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| match id.strip_prefix("new:") {
                Some(kind) => editor.bar_new(kind),
                None => editor.link(&id),
            });
        }
    });
    let weak = window.as_weak();
    window.on_fill_page(move |index| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| {
                editor.fill_page(usize::try_from(index).unwrap_or(usize::MAX))
            });
        }
    });
    let weak = window.as_weak();
    window.on_bar_per_page(move |per_page| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| {
                editor.set_bar_per_page(per_page);
                Ok(())
            });
        }
    });
    let weak = window.as_weak();
    window.on_key_unpin(move |index| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.unpin(index as usize));
        }
    });
    window.on_key_folder_open(on(|window| edit(window, true, Editor::open_folder)));
    window.on_key_folder_close(on(|window| {
        edit(window, true, |editor| {
            editor.close_folder();
            Ok(())
        })
    }));
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_try_key(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let model = window.get_deck();
        if !model.can_try || model.selected < 0 {
            return;
        }
        if let Some(key) = model.keys.row_data(model.selected as usize) {
            doing.try_key(&key.id);
        }
    });
    let weak = window.as_weak();
    window.on_find_key(move |words| {
        DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            let found = match &desk.editor {
                Some(editor) => editor::find(editor.settings(), &words),
                None => LATEST.with(|latest| editor::find(&latest.borrow().settings, &words)),
            };
            desk.found = found;
        });
        if let Some(window) = weak.upgrade() {
            redraw_deck(&window, true);
        }
    });
    let weak = window.as_weak();
    window.on_find_pick(move |index| {
        DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            let Some(spot) = desk.found.get(index as usize).cloned() else {
                return;
            };
            desk.found.clear();
            desk.library_open = false;
            match desk.editor.as_mut() {
                Some(editor) => editor.go_to(&spot),
                None => {
                    desk.deck = spot.deck;
                    desk.page = spot.page;
                    desk.picked = true;
                }
            }
        });
        if let Some(window) = weak.upgrade() {
            redraw_deck(&window, true);
        }
    });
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
    window.on_pick_slot(move |slot| {
        if let Some(window) = weak.upgrade() {
            edit(&window, false, |editor| {
                editor.pick_slot(Some(slot.as_str()).filter(|s| !s.is_empty()));
                Ok(())
            });
        }
    });
    let weak = window.as_weak();
    window.on_clear_slot(move || {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.clear_slot());
        }
    });
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_browse_field(move |name| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let action = DESK.with(|desk| {
            desk.borrow()
                .editor
                .as_ref()
                .and_then(|editor| editor.shown_action().map(str::to_string))
        });
        #[cfg(windows)]
        {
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
                    let icon = doing.program_icon(&path);
                    edit(&window, true, |editor| {
                        editor.set_app(&path, program.as_deref())?;
                        editor.use_program_icon(icon.as_deref())
                    });
                } else {
                    edit(&window, true, |editor| editor.set_path(&name, &path));
                }
            }
        }
        #[cfg(not(windows))]
        let _ = (&window, action, name, &doing);
    });
    let weak = window.as_weak();
    window.on_icon_group(move |group| {
        DESK.with(|desk| desk.borrow_mut().icon_group = group.to_string());
        if let Some(window) = weak.upgrade() {
            redraw_deck(&window, true);
        }
    });
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_set_icon(move |name| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        if name == "own-picture" {
            #[cfg(windows)]
            if let Some(file) = rfd::FileDialog::new()
                .add_filter("Pictures", &["png", "jpg", "jpeg"])
                .pick_file()
            {
                match doing.add_picture(&file) {
                    Ok(icon) => edit(&window, true, |editor| editor.set_icon(&icon)),
                    Err(problem) => edit(&window, true, |_| Err(problem)),
                }
            }
            #[cfg(not(windows))]
            let _ = &doing;
            return;
        }
        edit(&window, true, |editor| editor.set_icon(&name));
    });
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_set_field(move |name, value| {
        if let Some(window) = weak.upgrade() {
            if name == words::APP_PICK {
                // An app from the Start menu's list: its shortcut, and the program it starts
                let picked = LATEST.with(|latest| {
                    let view = latest.borrow();
                    let app = view.apps.iter().find(|app| app.name == value.as_str());
                    app.map(|app| app.path.clone())
                });
                if let Some(path) = picked {
                    let program = doing.program_of_shortcut(&path);
                    let icon = doing.program_icon(&path);
                    edit(&window, true, |editor| {
                        editor.set_app(&path, program.as_deref())?;
                        editor.use_program_icon(icon.as_deref())
                    });
                }
                return;
            }
            // A new mode shows or hides the scene to switch to
            let whole = name == "mode";
            edit_field(&window, whole, &name, &value);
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
    let weak = window.as_weak();
    window.on_key_pick(move |at, range| {
        if let (Some(window), Ok(at)) = (weak.upgrade(), usize::try_from(at)) {
            edit(&window, true, |editor| {
                editor.pick(at, range);
                Ok(())
            });
        }
    });
    window.on_keys_pick_all(on(|window| {
        edit(window, true, |editor| {
            editor.pick_all();
            Ok(())
        })
    }));
    window.on_keys_pick_none(on(|window| {
        edit(window, true, |editor| {
            editor.clear_picked();
            Ok(())
        })
    }));
    let weak = window.as_weak();
    window.on_keys_move(move |to| {
        if let (Some(window), Ok(to)) = (weak.upgrade(), usize::try_from(to)) {
            edit(&window, true, |editor| editor.move_picked(to));
        }
    });
    let weak = window.as_weak();
    window.on_keys_color(move |color| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.color_picked(&color));
        }
    });
    window.on_keys_remove(on(|window| edit(window, true, Editor::remove_picked)));
    window.on_keys_copy(on(|window| edit(window, true, Editor::copy_keys)));
    window.on_keys_from_obs(on(|window| {
        let scenes = DESK.with(|desk| desk.borrow().obs_scenes.clone());
        edit(window, true, |editor| editor.add_scene_keys(&scenes));
    }));
    window.on_keys_paste(on(|window| edit(window, true, Editor::paste_keys)));
    let weak = window.as_weak();
    window.on_move_key_to(move |from, to| {
        if let (Some(window), Ok(from), Ok(to)) =
            (weak.upgrade(), usize::try_from(from), usize::try_from(to))
        {
            edit(&window, true, |editor| {
                editor.move_key_to(from, to);
                Ok(())
            });
        }
    });
    window.on_remove_key(on(|window| edit(window, true, Editor::remove_key)));
    window.on_undo_edit(on(|window| {
        DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            let desk = &mut *desk;
            if let Some(editor) = desk.editor.as_mut() {
                desk.problems = editor.undo().err().into_iter().collect();
            }
        });
        redraw_deck(window, true);
    }));
    window.on_add_page(on(|window| edit(window, true, Editor::add_page)));
    let weak = window.as_weak();
    window.on_rename_page(move |name| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.rename_page(&name));
        }
    });
    window.on_remove_page(on(|window| edit(window, true, Editor::remove_page)));
    let weak = window.as_weak();
    window.on_set_page_icon(move |name| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.set_page_icon(&name));
        }
    });
    let weak = window.as_weak();
    window.on_set_deck_icon(move |name| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.set_deck_icon(&name));
        }
    });
    let weak = window.as_weak();
    window.on_tab_picked(move |index| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            let in_folder = desk.editor.as_ref().is_some_and(|e| e.folder.is_some());
            let strip = match &desk.editor {
                _ if in_folder => Vec::new(),
                Some(editor) => editor.profile().tabs(),
                None => LATEST.with(|latest| {
                    let latest = latest.borrow();
                    latest
                        .settings
                        .profiles
                        .get(desk.deck)
                        .map(deck_core::deck::Profile::tabs)
                        .unwrap_or_default()
                }),
            };
            let picked = if in_folder {
                Some(Tab::Page(index as usize))
            } else {
                strip.get(index as usize).copied()
            };
            match picked {
                // The phone's tools and lines have nothing to show here
                Some(Tab::Extra(name)) if deck_core::deck::TOOL_TABS.contains(&name) => {}
                Some(Tab::Line) => {}
                Some(Tab::Extra(name)) => desk.extra = name,
                Some(Tab::Page(page)) => {
                    desk.extra = "";
                    match desk.editor.as_mut() {
                        Some(editor) => editor.open_page(page),
                        None => desk.page = page,
                    }
                }
                None => {}
            }
        });
        redraw_deck(&window, true);
    });
    let weak = window.as_weak();
    window.on_move_tab(move |index, by| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| {
                editor.move_tab(index as usize, by as isize)
            });
        }
    });
    let weak = window.as_weak();
    window.on_toggle_tab(move |name| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.toggle_tab(&name));
        }
    });
    let weak = window.as_weak();
    window.on_add_line(move |index| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.add_line(index as usize));
        }
    });
    let weak = window.as_weak();
    window.on_remove_line(move |index| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.remove_line(index as usize));
        }
    });
    window.on_add_deck(on(|window| edit(window, true, Editor::add_deck)));
    let weak = window.as_weak();
    window.on_add_deck_from(move |id, name| {
        if let Some(window) = weak.upgrade() {
            let found = LATEST.with(|latest| found(&latest.borrow()));
            edit(&window, true, |editor| {
                editor.add_deck_from(&id, &name, &found)
            });
        }
    });
    let weak = window.as_weak();
    window.on_move_deck(move |index, by| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| {
                editor.move_deck(index as usize, by as isize)
            });
        }
    });
    let weak = window.as_weak();
    window.on_rename_deck(move |name| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.rename_deck(&name));
        }
    });
    window.on_remove_deck(on(|window| edit(window, true, Editor::remove_deck)));
    let weak = window.as_weak();
    window.on_set_auto_live(move |on| {
        if let Some(window) = weak.upgrade() {
            edit(&window, false, |editor| {
                editor.set_on_live(on);
                Ok(())
            });
        }
    });
    let weak = window.as_weak();
    window.on_set_auto_apps(move |text| {
        if let Some(window) = weak.upgrade() {
            edit(&window, false, |editor| editor.set_apps(&text));
        }
    });
    let doing = engine.clone();
    window.on_look_running(move || doing.fetch_running());
    // One program more, or one fewer (plan 6.64)
    let weak = window.as_weak();
    window.on_add_auto_app(move |text| {
        if let Some(window) = weak.upgrade() {
            edit(&window, false, |editor| {
                let mut apps = editor.profile().apps.clone();
                apps.push(text.trim().to_string());
                editor.set_apps(&apps.join(", "))
            });
        }
    });
    let weak = window.as_weak();
    window.on_remove_auto_app(move |index| {
        if let Some(window) = weak.upgrade() {
            edit(&window, false, |editor| {
                let mut apps = editor.profile().apps.clone();
                if (index as usize) < apps.len() {
                    apps.remove(index as usize);
                }
                editor.set_apps(&apps.join(", "))
            });
        }
    });
    let weak = window.as_weak();
    window.on_set_auto_hours(move |days, start, end| {
        if let Some(window) = weak.upgrade() {
            edit(&window, false, |editor| {
                editor.set_hours(&days, &start, &end)
            });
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
                paint(&window.global::<Theme>(), &view.settings);
            }
        });
    }
}

/// Windows is set to light (for the System look, plan 6.27); found when the window opens.
pub static SYSTEM_LIGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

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
    let (accent, _) =
        crate::looks::accent_for(&settings.accent, settings.accent_hue, settings.accent_light);
    let rgb = |c: Rgb| slint::Color::from_argb_encoded(0xFF00_0000 | c);
    theme.set_key_style(settings.key_style.as_str().into());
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

// Routines (module 76)

thread_local! {
    /// The routine being made or changed on the Routines page, and what's wrong with it.
    static ROUTINE: RefCell<Option<(crate::routine_editor::RoutineEditor, Vec<String>)>> =
        const { RefCell::new(None) };
}

/// The step list's words, "OBS · Change scene", and the action each one adds.
fn step_choices() -> Vec<(String, &'static str)> {
    editor::step_library("", "")
        .into_iter()
        .map(|kind| {
            (
                format!("{} · {}", editor::pack_name(kind.pack), kind.label),
                kind.id,
            )
        })
        .collect()
}

fn routines_model(view: &View) -> RoutinesModel {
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

fn show_routines(window: &AppWindow, view: &View) {
    let next = routines_model(view);
    window.set_routines(next);
}

fn redraw_routines(window: &AppWindow) {
    LATEST.with(|latest| show_routines(window, &latest.borrow()));
}

/// Change the routine being edited, then draw the page again.
fn edit_routine(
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
fn open_routine(window: &AppWindow, engine: &Engine, editor: crate::routine_editor::RoutineEditor) {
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

fn connect_routines(window: &AppWindow, engine: &Engine) {
    use crate::routine_editor::RoutineEditor;
    window.set_routine_steps(model(
        step_choices()
            .into_iter()
            .map(|(words, _)| words.into())
            .collect(),
    ));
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

thread_local! {
    /// The app's folder, where key pictures are kept, and the ones already read.
    static PICTURES: RefCell<(std::path::PathBuf, std::collections::HashMap<String, Option<slint::Image>>)> =
        RefCell::new(Default::default());
}

/// A key's own picture, as the window draws it; `None` if it isn't on this PC (a deck
/// shared from another PC): then the key shows its usual icon.
pub fn own_picture(id: &str) -> Option<slint::Image> {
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
                Some(slint::Image::from_rgba8(buffer))
            })
            .clone()
    })
}

/// The person's own picture (Settings › Profile), when this PC has it.
fn me_picture(settings: &deck_core::deck::Settings) -> Option<slint::Image> {
    deck_core::pictures::id_of(&settings.me_picture).and_then(own_picture)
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
