//! The Deck page: the deck's words for the window, and its buttons wired to the engine
//! and the editor (plan 6.101: split from the window's one file).

use super::*;
use deck_core::actions::ActionType;
use deck_core::deck::{Action, Key, Page, Profile, Settings};

pub(crate) fn colour(rgb: Option<(u8, u8, u8)>) -> slint::Color {
    let (r, g, b) = rgb.unwrap_or((0, 0, 0));
    slint::Color::from_rgb_u8(r, g, b)
}

pub(super) const ALL_GROUPS: &str = "All groups";

/// The Deck screen's model: the live deck, or the editor's working copy.
/// Where picked keys can go, as the Move to list shows them.
fn move_choices(desk: &Desk) -> ModelRc<SharedString> {
    let choices = desk
        .editor
        .as_ref()
        .map(Editor::move_choices)
        .unwrap_or_default();
    model(choices.into_iter().map(Into::into).collect())
}

pub(super) fn deck_model(view: &View, desk: &mut Desk) -> DeckModel {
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
    let tab_items = tab_items(&strip, &pages, profile, &settings);
    let tiles = shown_tiles(desk.editor.is_none(), &profile.pc_order, keys, view);
    // The key panel's key: one on the page, or one of the phone's bar's own
    let pin = desk.editor.as_ref().and_then(|editor| editor.pin);
    let key = match pin {
        Some(at) => match profile.pins_for(deck_page).get(at) {
            Some(deck_core::deck::Pin::Key(key)) => Some(key),
            _ => None,
        },
        None => selected.and_then(|index| keys.get(index)),
    };
    let shown_group = if desk.icon_group.is_empty() {
        crate::icon_groups::group_of(key.map(|k| k.icon.as_str()).unwrap_or_default())
    } else {
        desk.icon_group.as_str()
    };
    // The job shown: the tap's, or a long press's or two taps' (None while empty)
    let slot = desk.editor.as_ref().and_then(|e| e.slot);
    let doing = key.and_then(|key| match slot {
        None => Some(key),
        Some(slot) => key.job(slot),
    });
    let action = doing.and_then(|key| key.steps().get(step));
    let kind = action.and_then(|action| action_type(&action.id));
    let fields = field_items(action, key, view, desk);
    let library = library_items(desk, &settings);
    let (groups, group_counts) = library_groups(desk, &settings);
    let mut m = DeckModel {
        group_counts: model(group_counts),
        query: desk.query.as_str().into(),
        deck: deck as i32,
        in_use: deck == settings.active,
        pages: model(pages.iter().map(|p| p.name.as_str().into()).collect()),
        move_choices: move_choices(desk),
        page: page as i32,
        has_tools: tab_items
            .iter()
            .any(|tab| tab.under_more && tab.kind != "line"),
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
        waiting: desk.waiting || desk.held.is_some(),
        can_undo: desk.editor.as_ref().is_some_and(Editor::can_undo),
        selected: selected.map(|index| index as i32).unwrap_or(-1),
        pin_selected: pin.map(|at| at as i32).unwrap_or(-1),
        templates: model(if desk.editor.is_some() {
            template_groups(view, &settings)
        } else {
            Vec::new()
        }),
        step: step as i32,
        in_folder: folder_name.is_some(),
        folder_name: folder_name.unwrap_or_default().into(),
        // Saved and in use: tried as a phone would press it. Otherwise its steps run as
        // they are in the panel, for keys that don't need the saved deck
        can_try: pin.is_none()
            && key.is_some_and(|k| !k.is_folder())
            && ((desk.editor.as_ref().is_some_and(|e| !e.changed()) && deck == settings.active)
                || key.is_some_and(deck_core::hub::can_try_unsaved)),
        found: model(desk.found.iter().map(|s| s.words.as_str().into()).collect()),
        favourites: favourites_words(view, deck == settings.active).into(),
        fields: model(fields),
        library_open: desk.library_open,
        adding: desk.adding,
        adding_step: desk.adding_step,
        library: model(library),
        recent: model(recent_items(desk, &settings)),
        ready: model(ready_items(desk, &settings, view)),
        library_off: library_off(desk, &settings).into(),
        groups: model(groups),
        group: if desk.group.is_empty() {
            ALL_GROUPS.into()
        } else {
            editor::pack_name(&desk.group).into()
        },
        deck_name: profile.name.as_str().into(),
        page_name: pages[page].name.as_str().into(),
        problems: model(desk.problems.iter().map(|p| p.as_str().into()).collect()),
        ..Default::default()
    };
    fill_comes_up(&mut m, profile, view);
    fill_key(&mut m, key, doing, kind, slot, &settings);
    fill_shortcut(&mut m, profile, key);
    fill_icons(&mut m, key, desk, shown_group);
    fill_deck_lists(&mut m, desk.editor.as_ref(), &settings);
    fill_editor_counts(&mut m, desk, view, keys.len());
    fill_devices(&mut m, profile, &settings, keys);
    fill_bar(&mut m, profile, &bar_keys, deck_page, desk);
    m
}

/// A key's shortcut on the PC (plan 9.15): as typed, and what it does or what's wrong.
fn fill_shortcut(m: &mut DeckModel, profile: &Profile, key: Option<&Key>) {
    m.key_shortcut = key.map(|k| k.shortcut.as_str()).unwrap_or_default().into();
    let problem = key.and_then(|k| editor::shortcut_problem(profile, k));
    m.shortcut_wrong = problem.is_some();
    m.shortcut_said = match (problem, key.map(|k| k.shortcut.as_str())) {
        (Some(problem), _) => problem,
        (None, Some(keys)) if !keys.is_empty() => {
            format!("Press {keys} in any app on this PC to run this key")
        }
        _ => "Optional: a shortcut like Ctrl+Alt+1 runs this key from any app on this PC. Needs Ctrl, Alt or Win, or F13 to F24 alone".into(),
    }
    .into();
}

/// The deck tabs and the icons a tab can have.
fn fill_deck_lists(m: &mut DeckModel, editor: Option<&Editor>, settings: &Settings) {
    fill_decks(m, editor, settings);
    m.decks = model(
        settings
            .profiles
            .iter()
            .map(|p| p.name.as_str().into())
            .collect(),
    );
    m.deck_icons = model(
        settings
            .profiles
            .iter()
            .map(|p| crate::icons::tab_icon(&p.icon).into())
            .collect(),
    );
    m.tab_icons = model(
        crate::icons::TAB_ICONS
            .iter()
            .map(|name| IconChoice {
                name: (*name).into(),
                path: crate::icons::icon(name).into(),
            })
            .collect(),
    );
}

/// All your decks: each one's keys and ticks, while editing.
fn fill_decks(m: &mut DeckModel, editor: Option<&Editor>, settings: &Settings) {
    let Some(editor) = editor else {
        return;
    };
    let ticks: Vec<bool> = settings
        .profiles
        .iter()
        .map(|deck| editor.is_ticked(&deck.id))
        .collect();
    m.ticked = ticks.iter().filter(|on| **on).count() as i32;
    m.deck_ticks = model(ticks);
    m.deck_lines = model(
        settings
            .profiles
            .iter()
            .enumerate()
            .map(|(at, deck)| {
                let keys = match deck.every_key().len() {
                    1 => "1 key".to_string(),
                    count => format!("{count} keys"),
                };
                if at == settings.active {
                    format!("{keys} · on your phones now").into()
                } else {
                    keys.into()
                }
            })
            .collect(),
    );
}

/// The key picked: its words, its look and what it does.
fn fill_key(
    m: &mut DeckModel,
    key: Option<&Key>,
    doing: Option<&Key>,
    kind: Option<&ActionType>,
    slot: Option<&str>,
    settings: &Settings,
) {
    m.key_id = key.map(|k| k.id.as_str()).unwrap_or_default().into();
    m.key_module_off = key
        .and_then(|k| words::module_off(k, settings))
        .unwrap_or_default()
        .into();
    // The module to turn on, or the page switch ("plan") when the module is on (plan 6.108)
    m.key_module_id = key
        .and_then(|k| {
            deck_core::modules::key_module_off(k, settings)
                .map(|module| module.id)
                .or_else(|| {
                    k.steps()
                        .iter()
                        .filter_map(|action| deck_core::modules::switch_of_action(&action.id))
                        .find(|switch| !deck_core::modules::shows(settings, switch))
                })
        })
        .unwrap_or_default()
        .into();
    // A later tap's own name and icon while it's shown (plan 9.14); the key's otherwise
    let face = match slot.and_then(deck_core::deck::turn_index) {
        Some(_) => doing,
        None => key,
    };
    m.key_label = face.map(|k| k.label.as_str()).unwrap_or_default().into();
    m.key_color = key.map(|k| k.color.as_str()).unwrap_or_default().into();
    m.key_icon = face.map(|k| k.icon.as_str()).unwrap_or_default().into();
    m.key_icon_own = face.is_some_and(|k| deck_core::pictures::id_of(&k.icon).is_some());
    m.ways = key.map_or(1, |k| k.ways() as i32);
    m.max_ways = deck_core::deck::MAX_WAYS as i32;
    m.key_action = kind.map(|k| k.label).unwrap_or_default().into();
    m.key_group = kind
        .map(|k| editor::pack_name(k.pack))
        .unwrap_or_default()
        .into();
    m.key_folder = key.is_some_and(|k| k.is_folder());
    m.key_steps = doing.map(|k| k.steps().len() as i32).unwrap_or(0);
    m.slot = slot.unwrap_or_default().into();
    m.slot_empty = slot.is_some() && doing.is_none();
    m.can_long_press = key.is_some_and(|k| !k.is_folder() && !k.holds());
    m.slots_said = key.map(words::slots_said).unwrap_or_default().into();
    // Each way to press it that does something, for the dot on its tab
    let set = |name: &str| key.is_some_and(|k| k.job(name).is_some());
    m.long_set = set(deck_core::deck::LONG_PRESS);
    m.twice_set = set(deck_core::deck::DOUBLE_TAP);
    m.shift_set = set(deck_core::deck::SHIFT);
    m.key_pc_only = kind.is_some_and(|k| k.laptop_only);
    m.steps = model(
        doing
            .map(|k| {
                k.steps()
                    .iter()
                    .map(|a| editor::step_summary(a).into())
                    .collect()
            })
            .unwrap_or_default(),
    );
}

/// The icons to pick from, by group.
fn fill_icons(m: &mut DeckModel, key: Option<&Key>, desk: &Desk, shown_group: &str) {
    m.icon_groups = model(
        crate::icon_groups::GROUPS
            .iter()
            .map(|(group, _)| SharedString::from(*group))
            .collect(),
    );
    m.icon_group = shown_group.into();
    m.icons = model(if key.is_some() && desk.editor.is_some() {
        crate::icon_groups::in_group(shown_group)
            .into_iter()
            .map(|(name, path)| IconChoice {
                name: name.into(),
                path: path.into(),
            })
            .collect()
    } else {
        Vec::new()
    });
}

/// More tools or Fewer tools: the deck being edited learns it too.
pub(super) fn all_tools(window: &AppWindow, on: bool) {
    DESK.with(|desk| {
        if let Some(editor) = desk.borrow_mut().editor.as_mut() {
            editor.all_tools(on);
        }
    });
    redraw_deck(window, true); // a view that comes while editing leaves the fields alone
}

/// Edit keys for every device (final design): how many of this page's keys show on each
/// place of Show on, and how many of the deck's keys are picked for the watch.
fn fill_devices(m: &mut DeckModel, profile: &Profile, settings: &Settings, page_keys: &[Key]) {
    let tiles: Vec<KeyTile> = m.keys.iter().collect();
    m.all_tools = settings.edit_all_tools;
    m.device_counts = model(
        (0..5)
            .map(|place| {
                tiles
                    .iter()
                    .filter(|tile| tile.shown.row_data(place).unwrap_or(true))
                    .count() as i32
            })
            .collect(),
    );
    m.watch_picked = profile
        .pages
        .iter()
        .flat_map(|page| &page.keys)
        .flat_map(|key| {
            let inside: Vec<&deck_core::deck::Key> = match &key.body {
                deck_core::deck::Body::Folder(pages) => {
                    pages.iter().flat_map(|page| &page.keys).collect()
                }
                deck_core::deck::Body::Steps(_) => Vec::new(),
            };
            std::iter::once(key).chain(inside)
        })
        .filter(|key| key.on_watch)
        .count() as i32;
    let preview = |keys: Vec<&Key>, room: i32, own: bool| DevicePreview {
        names: model(keys.iter().map(|key| key.label.as_str().into()).collect()),
        ids: model(keys.iter().map(|key| key.id.as_str().into()).collect()),
        room,
        own,
    };
    let on = |place: &str| {
        page_keys
            .iter()
            .filter(|key| key.shows_on(place))
            .collect::<Vec<_>>()
    };
    let mini = crate::mini_deck::candidates(profile, &settings.mini_page);
    let watch = watch_candidates(profile, settings);
    m.device_previews = model(vec![
        preview(on("phone"), 0, false),
        preview(
            in_own_order(on("tablet"), &profile.tablet_order),
            0,
            !profile.tablet_order.is_empty(),
        ),
        preview(
            mini.iter().collect(),
            crate::mini_deck::ROOM as i32,
            !profile.mini_order.is_empty(),
        ),
        preview(
            watch.iter().collect(),
            deck_core::deck::WATCH_KEYS as i32,
            !profile.watch_order.is_empty(),
        ),
        preview(
            in_own_order(on("pc"), &profile.pc_order),
            0,
            !profile.pc_order.is_empty(),
        ),
    ]);
}

/// A page's keys in a device's own order (final design): the keys it names first, as it
/// has them, then the rest as the phone has them.
fn in_own_order<'a>(mut keys: Vec<&'a Key>, order: &[String]) -> Vec<&'a Key> {
    if !order.is_empty() {
        keys.sort_by_key(|key| {
            order
                .iter()
                .position(|id| *id == key.id)
                .unwrap_or(usize::MAX)
        });
    }
    keys
}

/// Every key the watch could show, in its order, as the phone works it out: the keys
/// picked with On the watch, or else the first page's, that a tap can run on a watch.
/// The first six are the ones it shows.
pub fn watch_candidates(profile: &Profile, settings: &Settings) -> Vec<Key> {
    let fits = |key: &Key| {
        !key.is_folder()
            && !key.holds()
            && key.shows_on("watch")
            && deck_core::modules::key_off(key, settings).is_none()
            // Bar keys too (final design, "The same bar key on every device"): the crown
            // steps them
            && key
                .steps()
                .first()
                .is_some_and(|step| !step.id.starts_with("number."))
    };
    let picked: Vec<Key> = profile
        .pages
        .iter()
        .flat_map(|page| &page.keys)
        .flat_map(|key| {
            let inside: Vec<&Key> = match &key.body {
                deck_core::deck::Body::Folder(pages) => {
                    pages.iter().flat_map(|page| &page.keys).collect()
                }
                deck_core::deck::Body::Steps(_) => Vec::new(),
            };
            std::iter::once(key).chain(inside)
        })
        .filter(|key| key.on_watch && fits(key))
        .cloned()
        .collect();
    let keys = if picked.is_empty() {
        profile
            .pages
            .first()
            .map(|page| page.keys.iter().filter(|key| fits(key)).cloned().collect())
            .unwrap_or_default()
    } else {
        picked
    };
    deck_core::deck::in_order(keys, &profile.watch_order)
}

/// What the editor holds: keys picked and copied, and scenes OBS lacks.
fn fill_editor_counts(m: &mut DeckModel, desk: &mut Desk, view: &View, key_count: usize) {
    m.picked = model({
        let picked = desk
            .editor
            .as_ref()
            .map(|editor| editor.picked().to_vec())
            .unwrap_or_default();
        (0..key_count).map(|at| picked.contains(&at)).collect()
    });
    m.obs_missing = {
        desk.obs_scenes = if view.obs.connected {
            view.names.scenes.clone()
        } else {
            Vec::new()
        };
        desk.editor
            .as_ref()
            .map(|editor| editor.missing_scenes(&desk.obs_scenes).len() as i32)
            .unwrap_or(0)
    };
    m.lost_keys = desk
        .editor
        .as_ref()
        .map(|editor| editor.lost_scene_keys(&desk.obs_scenes).join(", "))
        .unwrap_or_default()
        .into();
    m.copied_count = desk
        .editor
        .as_ref()
        .map(|editor| editor.copied_count() as i32)
        .unwrap_or(0);
    m.picked_count = desk
        .editor
        .as_ref()
        .map(|editor| editor.picked().len() as i32)
        .unwrap_or(0);
}

/// The phone's strip as tabs: pages, Sounds and Chat, and the lines between them.
fn tab_items(
    strip: &[Tab],
    pages: &[Page],
    profile: &Profile,
    settings: &Settings,
) -> Vec<TabItem> {
    // Sounds and Chat stay in sight; the phone's tools, and a line with nothing but tools
    // after it, sit under More outside Edit deck
    let tool = |tab: &Tab| matches!(tab, Tab::Extra(name) if !matches!(*name, "sounds" | "chat"));
    let under_more = |at: usize| match &strip[at] {
        Tab::Line => strip[at + 1..]
            .iter()
            .find(|tab| !matches!(tab, Tab::Line))
            .is_none_or(tool),
        tab => tool(tab),
    };
    strip
        .iter()
        .enumerate()
        .map(|(at, t)| match t {
            Tab::Page(index) => TabItem {
                name: pages[*index].name.as_str().into(),
                kind: "page".into(),
                hidden: false,
                icon: crate::icons::tab_icon(&pages[*index].icon).into(),
                under_more: false,
            },
            Tab::Extra(name) => TabItem {
                name: tab_name(name).into(),
                kind: (*name).into(),
                hidden: profile.hide_tabs.iter().any(|h| h == name)
                    || !deck_core::modules::shows_tab(settings, name),
                icon: tool_icon(name).into(),
                under_more: under_more(at),
            },
            Tab::Line => TabItem {
                name: SharedString::new(),
                kind: "line".into(),
                hidden: false,
                icon: SharedString::new(),
                under_more: under_more(at),
            },
        })
        .collect()
}

/// The page's keys as the window draws them.
/// Viewing, not editing: the PC's deck page in its own order, if it has one (Edit for ›
/// PC deck); a click goes by the tile's own key, so the order only moves the keys.
fn shown_tiles(viewing: bool, order: &[String], keys: &[Key], view: &View) -> Vec<KeyTile> {
    if viewing && !order.is_empty() {
        key_tiles(&deck_core::deck::in_order(keys.to_vec(), order), view)
    } else {
        key_tiles(keys, view)
    }
}

pub(super) fn key_tiles(keys: &[Key], view: &View) -> Vec<KeyTile> {
    words::tiles(keys, view)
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
            own_frames: tile.own_picture.as_deref().map_or(1, |id| own_motion(id).0),
            own_ms: tile.own_picture.as_deref().map_or(0, |id| own_motion(id).1),
            shown: std::rc::Rc::new(slint::VecModel::from(tile.shown.to_vec())).into(),
            on_watch: tile.on_watch,
            kept_off: tile.kept_off.as_str().into(),
            bar: tile.level.is_some(),
            level: tile.level.map_or(-1, i32::from),
            muted: tile.muted,
            warmth: tile.warmth,
            steps: tile.steps,
            timer_fill: tile.timer_fill.map_or(-1, i32::from),
            bar_step: i32::from(tile.bar_step),
            bar_travel: f32::from(tile.bar_travel) / 100.0,
            does: tile.does.as_str().into(),
        })
        .collect()
}

/// The boxes of the step being changed, each with its error if it has one.
fn field_items(
    action: Option<&Action>,
    key: Option<&Key>,
    view: &View,
    desk: &Desk,
) -> Vec<FieldItem> {
    match action {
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
                ask: editor::ask_for(&action.id, &field.name).into(),
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// What a key can do, as the library lists it for the words and the group picked.
fn library_item(kind: &ActionType) -> LibraryItem {
    LibraryItem {
        id: kind.id.into(),
        label: kind.label.into(),
        group: editor::pack_name(kind.pack).into(),
        pc_only: kind.laptop_only,
        icon: crate::icons::icon(kind.icon).into(),
    }
}

fn library_items(desk: &Desk, settings: &Settings) -> Vec<LibraryItem> {
    if desk.library_open {
        let list = if desk.adding_step {
            editor::step_library(&desk.query, &desk.group)
        } else {
            editor::library(&desk.query, &desk.group)
        };
        // Only what the modules switched on add (plan 6.35)
        list.into_iter()
            .filter(|kind| {
                deck_core::modules::is_on(
                    settings,
                    deck_core::modules::module_of_action(kind.id, kind.pack),
                )
            })
            .map(library_item)
            .collect()
    } else {
        Vec::new()
    }
}

/// The last actions picked (plan 6.70), over the types: what still fits here and is on.
fn recent_items(desk: &Desk, settings: &Settings) -> Vec<LibraryItem> {
    if !desk.library_open {
        return Vec::new();
    }
    settings
        .recent_actions
        .iter()
        .filter_map(|id| action_type(id))
        .filter(|kind| {
            (desk.adding_step || !kind.step_only)
                && deck_core::modules::is_on(
                    settings,
                    deck_core::modules::module_of_action(kind.id, kind.pack),
                )
        })
        .map(library_item)
        .collect()
}

/// Ready-made keys of several steps (plan 6.71), while adding a key: those whose steps
/// all fit the modules that are on.
fn ready_items(desk: &Desk, settings: &Settings, view: &View) -> Vec<LibraryItem> {
    if !desk.library_open || !desk.adding || desk.adding_step {
        return Vec::new();
    }
    let found = found(view);
    crate::templates::READY_KEYS
        .iter()
        .filter(|(.., obs)| !obs || deck_core::modules::shows(settings, "obs"))
        .filter_map(|(id, line, ..)| {
            let key = crate::templates::ready_key(id, &found)?;
            deck_core::modules::key_module_off(&key, settings)
                .is_none()
                .then(|| LibraryItem {
                    id: format!("ready:{id}").into(),
                    label: key.label.as_str().into(),
                    group: (*line).into(),
                    pc_only: false,
                    icon: crate::icons::icon("steps").into(),
                })
        })
        .collect()
}

/// When the library shows nothing for the words typed, the switched-off modules whose
/// actions would match ("Gaming, Sounds"), so the person knows where they went.
fn library_off(desk: &Desk, settings: &Settings) -> String {
    if !desk.library_open || !library_items(desk, settings).is_empty() {
        return String::new();
    }
    let list = if desk.adding_step {
        editor::step_library(&desk.query, &desk.group)
    } else {
        editor::library(&desk.query, &desk.group)
    };
    let mut names: Vec<&str> = Vec::new();
    for kind in list {
        let id = deck_core::modules::module_of_action(kind.id, kind.pack);
        if !deck_core::modules::is_on(settings, id) {
            if let Some(module) = deck_core::modules::module(id) {
                if !names.contains(&module.name) {
                    names.push(module.name);
                }
            }
        }
    }
    names.join(", ")
}

/// The library's groups and how many actions each has.
fn library_groups(desk: &Desk, settings: &Settings) -> (Vec<SharedString>, Vec<i32>) {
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
            && deck_core::modules::is_on(settings, deck_core::modules::module_of_action("", pack))
        {
            groups.push(SharedString::from(*name));
            group_counts.push(count as i32);
        }
    }
    (groups, group_counts)
}

/// New deck's choices: the starting decks, then the ready decks for apps by group.
fn template_groups(view: &View, settings: &Settings) -> Vec<TemplateGroup> {
    let found = found(view);
    // Starting decks first, then the ready decks for your apps (plan 9.3) by group
    let mut groups: Vec<(String, Vec<TemplateCard>)> = vec![(
        "Starting decks".into(),
        crate::templates::TEMPLATES
            .iter()
            .filter(|template| deck_core::modules::template_shows(settings, template.uses))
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
        .filter(|ready| !ready.needs_obs() || deck_core::modules::shows(settings, "obs"))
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
}

/// Comes up by itself: when this deck shows on the phones.
fn fill_comes_up(m: &mut DeckModel, profile: &Profile, view: &View) {
    m.auto_live = profile.on_live;
    m.auto_apps = profile.apps.join(", ").into();
    m.auto_day_on = model(
        (0..7u8)
            .map(|day| {
                profile
                    .hours
                    .as_ref()
                    .is_some_and(|h| h.days.contains(&day))
            })
            .collect(),
    );
    m.auto_app_list = model(profile.apps.iter().map(|app| app.as_str().into()).collect());
    m.running_apps = model(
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
    );
    m.auto_days = profile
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
        .into();
    m.auto_start = profile
        .hours
        .as_ref()
        .map(|h| deck_core::times::shown(&h.start))
        .unwrap_or_default()
        .into();
    m.auto_end = profile
        .hours
        .as_ref()
        .map(|h| deck_core::times::shown(&h.end))
        .unwrap_or_default()
        .into();
}

/// The phone's bar for the page open, and what can go on it.
fn fill_bar(m: &mut DeckModel, profile: &Profile, bar_keys: &[Key], deck_page: usize, desk: &Desk) {
    m.bar = model(
        bar_keys
            .iter()
            .map(|key| key.label.as_str().into())
            .collect(),
    );
    m.bar_full = bar_keys.len() >= deck_core::deck::MAX_BAR_KEYS;
    m.bar_per_page = profile.bar_per_page;
    m.bar_own = profile
        .pages
        .get(deck_page)
        .is_some_and(|page| page.bar.is_some());
    m.bar_page = profile
        .pages
        .get(deck_page)
        .map(|page| page.name.as_str())
        .unwrap_or_default()
        .into();
    m.bar_choices = model(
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
    );
}

/// Draw the Deck screen again after one of its own changes. `whole`: false keeps the
/// editor's fields as they are, so typing in one never loses its place.
pub(super) fn redraw_deck(window: &AppWindow, whole: bool) {
    let mut next = LATEST
        .with(|latest| DESK.with(|desk| deck_model(&latest.borrow(), &mut desk.borrow_mut())));
    // The keys change in place, never as a new list: a new list remakes every key on
    // screen, and the one being dragged lost its drag and stayed stuck half-way (owner,
    // 13 Dec). OBS's state or a phone's battery redraws the deck every few seconds
    let now = window.get_deck();
    // So do the tabs, tiles and lists, which would lose the keyboard's place; not the
    // editor's fields, which are the next key's when another key is picked
    same_lists!(now, next:
        keys, device_counts, device_previews, decks, deck_lines, deck_ticks, deck_icons,
        tab_icons, pages, move_choices, tabs, icons, icon_groups, found, library, recent,
        ready, groups, group_counts, auto_day_on, auto_app_list, running_apps, problems, bar,
        picked, bar_choices,
    );
    if whole {
        window.set_deck(next);
    } else {
        let mut now = now;
        now.keys = next.keys;
        now.changed = next.changed;
        now.problems = next.problems;
        // Edit for: the counts follow each change (Show on, On the watch)
        now.device_counts = next.device_counts;
        now.watch_picked = next.watch_picked;
        // The programs list is no box being typed in: a program added or taken off shows
        // at once (it stayed as it was until the panel closed), and the open programs come
        // a moment after "Comes up by itself" opens
        now.auto_app_list = next.auto_app_list;
        now.running_apps = next.running_apps;
        // A pinned key's new name shows on the phone's bar as it's typed (owner, 16 Dec)
        if !now.bar.iter().eq(next.bar.iter()) {
            now.bar = next.bar;
        }
        window.set_deck(now);
    }
    // Edit deck saves itself (final design): a moment after the last change
    super::deck_files::save_soon(window);
}

/// Do something to the editor's working copy; a problem is shown above the keys.
pub(super) fn edit(
    window: &AppWindow,
    whole: bool,
    change: impl FnOnce(&mut Editor) -> Result<(), String>,
) {
    hide_undo_bar(window);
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

/// A change that can be undone, then the Undo bar with what happened (final design): "Key
/// removed" and Undo for 10 seconds. Nothing shows when the change didn't happen.
fn edit_with_undo(
    window: &AppWindow,
    note: impl FnOnce(&Editor) -> String,
    change: impl FnOnce(&mut Editor) -> Result<(), String>,
) {
    let mut said = None;
    edit(window, true, |editor| {
        let words = note(editor);
        change(editor)?;
        said = Some(words);
        Ok(())
    });
    if let Some(words) = said {
        window.set_undo_note(words.into());
        window.set_undo_serial(window.get_undo_serial().wrapping_add(1));
    }
}

/// Another change after a removal: the bar's Undo would now undo that change instead, so
/// the bar goes (Ctrl+Z and the Undo button still step back through every change).
fn hide_undo_bar(window: &AppWindow) {
    if !window.get_undo_note().is_empty() {
        window.set_undo_note("".into());
        window.set_undo_serial(window.get_undo_serial().wrapping_add(1));
    }
}

/// "Gameplay moved to row 2, column 2": where a moved key landed, counted from 1.
pub fn moved_words(label: &str, to: usize, columns: i32) -> String {
    let columns = usize::try_from(columns).unwrap_or(1).max(1);
    format!(
        "{label} moved to row {}, column {}",
        to / columns + 1,
        to % columns + 1
    )
}

/// "Key removed", "3 keys removed": what Remove takes off, said before it goes.
fn removed_words(count: usize) -> String {
    match count {
        1 => "Key removed".into(),
        n => format!("{n} keys removed"),
    }
}

/// A key's box changed (plan 6.65): what is wrong goes under that box, not to the top of
/// the page, and goes as soon as it's put right.
pub(super) fn edit_field(window: &AppWindow, whole: bool, name: &str, value: &str) {
    hide_undo_bar(window);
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

pub(super) const OBS_OWN_MIC: &str = "OBS's own mic";
pub(super) const NO_SCENE: &str = "No scene";

/// The mic and desktop audio as OBS names them now (or as Mic Guard last knew the mic).
/// What OBS has, for a template's keys: its scenes and the mic it names.
pub(super) fn found(view: &View) -> crate::templates::Found {
    let (mic, desktop) = sound_sources(view);
    // The first light that answered at the last read: its app, and a Hue room
    let light = view
        .lights
        .iter()
        .find(|light| light.problem.is_empty())
        .map(|light| (light.app.clone(), light.room.clone()));
    // Only a source OBS itself says is of that kind: never a guess
    let first_of = |start: &str| {
        let named = |name: &&String| {
            let kind = view.names.kinds.get(*name);
            kind.is_some_and(|kind| kind.starts_with(start))
        };
        view.names.sources.iter().find(named).cloned()
    };
    crate::templates::Found {
        scenes: if view.obs.connected {
            view.names.scenes.clone()
        } else {
            Vec::new()
        },
        mic: (!mic.is_empty()).then_some(mic),
        desktop: (!desktop.is_empty()).then_some(desktop),
        light,
        obs: view.settings.use_obs || view.obs.connected,
        apps: crate::setup::apps_found(&view.apps)
            .into_iter()
            .map(|(name, ..)| name)
            .collect(),
        browser: first_of("browser_source"),
        text: first_of("text_"),
    }
}

/// The Settings screen's model, from the settings in use and OBS's own names.
/// The Deck page's suggestion, for the deck in use only (the one the counts are for).
pub(super) fn favourites_words(view: &View, in_use: bool) -> String {
    if !in_use
        || view.settings.suggestions_off
        || view.settings.quiet_mode
        || view.settings.profiles.is_empty()
    {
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

/// One card of New deck (plan 6.29): "Zoom: mute" shows as "mute" (the card names the app); its first three keys as chips, and how many more.
pub(super) fn template_card(
    id: &str,
    name: &str,
    line: &str,
    icon: &'static str,
    keys: Vec<String>,
    obs: bool,
) -> TemplateCard {
    let short = |count: usize| -> Vec<SharedString> {
        keys.iter()
            .take(count)
            .map(|key| {
                SharedString::from(key.split_once(": ").map_or(key.as_str(), |(_, rest)| rest))
            })
            .collect()
    };
    TemplateCard {
        id: id.into(),
        name: name.into(),
        line: line.into(),
        icon: icon.into(),
        more: keys.len().saturating_sub(3) as i32,
        chips: model(short(3)),
        names: model(short(12)),
        icons: Default::default(),
        obs,
        at: 0,
        at_no_obs: 0,
        first: false,
    }
}

/// A starting deck's icon: its module's.
pub(super) fn template_icon(id: &str) -> &'static str {
    match id {
        "streaming" | "recording" => module_icon("streaming"),
        "meetings" | "work" | "presenting" | "coding" => module_icon("work"),
        "editing" => module_icon("editing"),
        "gaming" | "scores" => module_icon("gaming"),
        "everyday" | "study" | "browser" => module_icon("everyday"),
        _ => module_icon("core"),
    }
}

/// A ready deck's icon when it has none of its own: its group's.
pub(super) fn group_icon(group: &str) -> &'static str {
    match group {
        "Editing apps" => module_icon("editing"),
        "Office" => module_icon("work"),
        "Gaming" => module_icon("gaming"),
        "Streaming" => module_icon("streaming"),
        _ => module_icon("everyday"),
    }
}

/// The name a tab other than a page wears in Edit deck.
pub(super) fn tab_name(name: &str) -> &'static str {
    match name {
        "sounds" => "Sounds",
        "chat" => "Chat",
        "preview" => "Preview",
        "plan" => "Plan",
        "focus" => "Focus",
        "levels" => "Levels",
        "stats" => "Stats",
        _ => "",
    }
}

/// The icon of one of the phone's tools, as the phone draws it (plan 6.25).
pub(super) fn tool_icon(name: &str) -> &'static str {
    match name {
        "preview" => crate::icons::icon("eye"),
        "plan" => crate::icons::icon("list"),
        "focus" => crate::icons::icon("hourglass"),
        "levels" => crate::icons::icon("gauge"),
        "stats" => crate::icons::icon("chart"),
        _ => "",
    }
}
pub(super) fn connect_deck(window: &AppWindow, engine: &Engine) {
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
    let timing = engine.clone();
    window.on_deck_timer_start(move |key, minutes| timing.timer_pick(&key, minutes.max(0) as u32));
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
        } else if let Some(minutes) = timer_to_pick(&doing.snapshot(), &key.id) {
            // A timer key that isn't running lists its lengths first (final design)
            window.set_deck_timer_name(key.label.clone());
            window.set_deck_timer_picked(minutes as i32);
            window.set_deck_timer_for(key.id.clone());
            None
        } else {
            super::press_or_ask(&window, &doing, &key.id);
            None
        };
        DESK.with(|desk| {
            desk.borrow_mut().problems = problem.map(|p| vec![p.to_string()]).unwrap_or_default()
        });
        redraw_deck(&window, true);
    });
    // A bar key (final design): the level dragged or turned to, for the sound that key names
    let weak = window.as_weak();
    let doing = engine.clone();
    window.on_key_level(move |index, level| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let model = window.get_deck();
        if !model.in_use {
            return;
        }
        if let Some(key) = model.keys.row_data(index.max(0) as usize) {
            // An up and down bar's wheel notch comes as -1 or 101: one step
            match level {
                ..0 => doing.step(&key.id, -1),
                101.. => doing.step(&key.id, 1),
                _ => doing.set_level(&key.id, level as u8),
            }
        }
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
    connect_editing(window, engine);
    connect_key_panel(window);
    connect_find(window, engine);
    connect_key_fields(window, engine);
    connect_key_moves(window);
    connect_drops(window);
    connect_quick_edit(window);
    connect_devices(window);
    connect_pages_and_decks(window);
    connect_deck_list(window);
    connect_comes_up(window, engine);
}

/// Edit deck: opening it, saving and cancelling, the deck or one key.
fn connect_editing(window: &AppWindow, engine: &Engine) {
    super::deck_files::save_with(engine);
    // While live, Apply now sends the waiting change to the phones at once
    window.on_apply_now(on(window, |window| {
        super::deck_files::save_now(window, true)
    }));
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
    window.on_cancel_edit(on(window, |window| {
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
    window.on_cancel_key(on(window, |window| {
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
}

/// The key panel: what a key does, its steps, folders and the phone's bar.
fn connect_key_panel(window: &AppWindow) {
    window.on_add_key(on(window, |window| {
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
    window.on_change_action(on(window, |window| {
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
            now.library_off = next.library_off;
            now.query = next.query;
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
            now.library_off = next.library_off;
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
            let ready = id.strip_prefix("ready:").map(|id| {
                let found = LATEST.with(|latest| found(&latest.borrow()));
                crate::templates::ready_key(id, &found)
            });
            edit(&window, true, |editor| {
                if let Some(key) = ready {
                    return editor.add_ready_key(key.ok_or("That key can't be made here")?);
                }
                editor.note_recent(&id);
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
    window.on_library_close(on(window, |window| {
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
    window.on_key_step_add(on(window, |window| {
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
    window.on_key_step_drop(on(window, |window| edit(window, true, Editor::remove_step)));
    let weak = window.as_weak();
    window.on_key_step_shift(move |by| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.move_step(by as isize));
        }
    });
    window.on_key_folder_make(on(window, |window| edit(window, true, Editor::make_folder)));
    let weak = window.as_weak();
    window.on_fill_page(move |index| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| {
                editor.fill_page(usize::try_from(index).unwrap_or(usize::MAX))
            });
        }
    });
    connect_bar(window);
    window.on_key_folder_open(on(window, |window| edit(window, true, Editor::open_folder)));
    window.on_key_folder_close(on(window, |window| {
        edit(window, true, |editor| {
            editor.close_folder();
            Ok(())
        })
    }));
}

/// The phone's bar in Edit deck: pinning, linking, and its own keys opened, moved and taken off.
fn connect_bar(window: &AppWindow) {
    window.on_key_pin(on(window, |window| edit(window, true, Editor::pin)));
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
    window.on_bar_per_page(move |per_page| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| {
                editor.set_bar_per_page(per_page);
                Ok(())
            });
        }
    });
    let weak = window.as_weak();
    window.on_key_open_pin(move |index| {
        if let Some(window) = weak.upgrade() {
            DESK.with(|desk| {
                let mut desk = desk.borrow_mut();
                desk.library_open = false;
                desk.icon_group.clear();
            });
            edit(&window, true, |editor| editor.select_pin(index as usize));
        }
    });
    let weak = window.as_weak();
    window.on_key_move_pin(move |from, to| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| {
                editor.move_pin(from as usize, to as usize)
            });
        }
    });
    let weak = window.as_weak();
    window.on_key_pin_to_deck(move |index| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.pin_to_deck(index as usize));
        }
    });
    let weak = window.as_weak();
    window.on_key_unpin(move |index| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.unpin(index as usize));
        }
    });
}

/// Trying a key, and Find a key.
fn connect_find(window: &AppWindow, engine: &Engine) {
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
        let saved_and_used = DESK
            .with(|desk| desk.borrow().editor.as_ref().is_some_and(|e| !e.changed()))
            && model.in_use;
        if saved_and_used {
            if let Some(key) = model.keys.row_data(model.selected as usize) {
                doing.try_key(&key.id);
            }
            return;
        }
        // Not saved yet: the key as it is in the panel
        let draft = DESK.with(|desk| {
            let desk = desk.borrow();
            let editor = desk.editor.as_ref()?;
            editor
                .pages()
                .get(editor.page)?
                .keys
                .get(model.selected as usize)
                .cloned()
        });
        if let Some(key) = draft {
            doing.try_unsaved(key);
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
}

/// The key panel's boxes: name, colour, picture, icon and the action's fields.
fn connect_key_fields(window: &AppWindow, engine: &Engine) {
    let weak = window.as_weak();
    window.on_set_label(move |text| {
        if let Some(window) = weak.upgrade() {
            edit(&window, false, |editor| editor.set_label(&text));
        }
    });
    let weak = window.as_weak();
    window.on_set_shortcut(move |text| {
        if let Some(window) = weak.upgrade() {
            edit(&window, false, |editor| editor.set_shortcut(&text));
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
                .add_filter("Pictures", &["png", "jpg", "jpeg", "gif"])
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
}

/// Moving and picking keys, several at once, and Undo.
/// The key menu's quick edit (final design, "Quick edit on a key").
fn connect_quick_edit(window: &AppWindow) {
    // Quick edit: the name typed in the key's menu, saved as it's typed
    let weak = window.as_weak();
    window.on_key_rename(move |key, text| {
        if let (Some(window), Ok(key)) = (weak.upgrade(), usize::try_from(key)) {
            edit(&window, true, |editor| editor.rename_key(key, &text));
        }
    });
}

/// A dragged key let go on a folder or on a page's tab.
fn connect_drops(window: &AppWindow) {
    // A key let go on a folder (plan 6.60): into it; what happened is said, with Undo
    let weak = window.as_weak();
    window.on_key_to_folder(move |key, folder| {
        if let (Some(window), Ok(key), Ok(folder)) = (
            weak.upgrade(),
            usize::try_from(key),
            usize::try_from(folder),
        ) {
            let name = |editor: &Editor| {
                editor
                    .page()
                    .keys
                    .get(folder)
                    .map_or("Key moved".to_string(), |to| {
                        format!("Key moved into {}", to.label)
                    })
            };
            edit_with_undo(&window, name, |editor| {
                editor.move_key_to_folder(key, folder)?;
                editor.take_note();
                Ok(())
            });
        }
    });
    let weak = window.as_weak();
    window.on_key_to_tab(move |key, tab| {
        if let (Some(window), Ok(key), Ok(tab)) =
            (weak.upgrade(), usize::try_from(key), usize::try_from(tab))
        {
            edit(&window, true, |editor| {
                // A folder's tabs are its pages; a deck's tabs mix pages with the phone's
                // tools and lines, and only a page takes a key
                let page = if editor.folder.is_some() {
                    Some(tab)
                } else {
                    match editor.profile().tabs().get(tab) {
                        Some(Tab::Page(page)) => Some(*page),
                        _ => None,
                    }
                };
                match page {
                    Some(page) => editor.move_key_to_page(key, page),
                    None => Err("Only a page takes keys".into()),
                }
            });
            if DESK.with(|desk| desk.borrow().problems.is_empty()) {
                window.set_undo_note("Key moved".into());
                window.set_undo_serial(window.get_undo_serial().wrapping_add(1));
            }
        }
    });
}

fn connect_key_moves(window: &AppWindow) {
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
    window.on_keys_pick_all(on(window, |window| {
        edit(window, true, |editor| {
            editor.pick_all();
            Ok(())
        })
    }));
    window.on_keys_pick_none(on(window, |window| {
        edit(window, true, |editor| {
            editor.clear_picked();
            Ok(())
        })
    }));
    let weak = window.as_weak();
    window.on_keys_move(move |to| {
        if let (Some(window), Ok(to)) = (weak.upgrade(), usize::try_from(to)) {
            edit_with_undo(
                &window,
                |editor| match editor.move_choices().get(to) {
                    Some(place) => format!("Moved to {place}"),
                    None => "Moved".into(),
                },
                |editor| editor.move_picked_choice(to),
            );
        }
    });
    let weak = window.as_weak();
    window.on_keys_color(move |color| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.color_picked(&color));
        }
    });
    window.on_keys_remove(on(window, |window| {
        edit_with_undo(
            window,
            |editor| removed_words(editor.picked().len()),
            Editor::remove_picked,
        )
    }));
    window.on_keys_copy(on(window, |window| edit(window, true, Editor::copy_keys)));
    window.on_keys_from_obs(on(window, |window| {
        let scenes = DESK.with(|desk| desk.borrow().obs_scenes.clone());
        edit(window, true, |editor| editor.add_scene_keys(&scenes));
    }));
    window.on_keys_paste(on(window, |window| edit(window, true, Editor::paste_keys)));
    let weak = window.as_weak();
    window.on_move_key_to(move |from, to, columns| {
        if let (Some(window), Ok(from), Ok(to)) =
            (weak.upgrade(), usize::try_from(from), usize::try_from(to))
        {
            // By drag or by Ctrl and an arrow (final design): the Undo bar says where the key
            // went, which Narrator reads, as "Gameplay moved to row 2, column 2"
            edit_with_undo(
                &window,
                |editor| {
                    let label = editor.page().keys.get(from).map(|key| key.label.clone());
                    moved_words(label.as_deref().unwrap_or("Key"), to, columns)
                },
                |editor| {
                    if editor.move_key_to(from, to) {
                        Ok(())
                    } else {
                        Err("That key can't move there".into())
                    }
                },
            );
        }
    });
    window.on_remove_key(on(window, |window| {
        edit_with_undo(window, |_| removed_words(1), Editor::remove_key)
    }));
    window.on_key_duplicate(on(window, |window| {
        edit(window, true, Editor::duplicate_key)
    }));
    // The key menu's Show on and On the watch: they save like any change, and Ctrl+Z puts
    // them back
    let weak = window.as_weak();
    window.on_key_show_on(move |key, place| {
        let place = usize::try_from(place)
            .ok()
            .and_then(|at| deck_core::deck::PLACES.get(at));
        if let (Some(window), Ok(key), Some(place)) = (weak.upgrade(), usize::try_from(key), place)
        {
            edit(&window, true, |editor| editor.toggle_shown_on(key, place));
        }
    });
    let weak = window.as_weak();
    window.on_key_on_watch(move |key| {
        if let (Some(window), Ok(key)) = (weak.upgrade(), usize::try_from(key)) {
            edit(&window, true, |editor| editor.toggle_on_watch(key));
        }
    });
    window.on_undo_edit(on(window, |window| {
        DESK.with(|desk| {
            let mut desk = desk.borrow_mut();
            let desk = &mut *desk;
            if let Some(editor) = desk.editor.as_mut() {
                desk.problems = editor.undo().err().into_iter().collect();
            }
        });
        redraw_deck(window, true);
    }));
}

/// Pages, the phone's tabs and decks: adding, naming, moving and removing.
/// Edit for › Watch (final design): the watch takes the phone's first keys.
fn connect_devices(window: &AppWindow) {
    let weak = window.as_weak();
    window.on_watch_from_phone(move || {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.watch_from_phone());
        }
    });
    // Edit for › Watch or Mini deck: an order of its own starts as the order it has now
    let weak = window.as_weak();
    window.on_device_own_order(move |device, own| {
        if let Some(window) = weak.upgrade() {
            let ids: Vec<String> = window
                .get_deck()
                .device_previews
                .row_data(device.max(0) as usize)
                .map(|preview| preview.ids.iter().map(|id| id.to_string()).collect())
                .unwrap_or_default();
            edit(&window, true, |editor| {
                editor.set_own_order(device_name(device), own, ids.clone())
            });
        }
    });
    let weak = window.as_weak();
    window.on_device_move(move |device, id, by| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| {
                editor.move_in_order(device_name(device), &id, by)
            });
        }
    });
}

/// A timer key that isn't running, as the phone works it out: Some(the listed length its
/// list opens on), from its own minutes; None for any other key, or one that's running.
pub fn timer_to_pick(view: &View, id: &str) -> Option<u32> {
    let key = view
        .settings
        .profile()
        .pages
        .iter()
        .flat_map(|page| &page.keys)
        .find(|key| key.id == id)?;
    if !matches!(key.steps(), [step] if step.id == "countdown") {
        return None;
    }
    let words = &view.state["keyWords"][id];
    if matches!(words["tone"].as_str(), Some("on" | "over")) {
        return None;
    }
    let own: u32 = words["text"]
        .as_str()
        .and_then(|text| text.split(':').next())
        .and_then(|minutes| minutes.trim().parse().ok())
        .or_else(|| {
            key.steps()
                .first()
                .and_then(|step| step.field("minutes"))
                .and_then(|m| m.parse().ok())
        })
        .unwrap_or(5);
    deck_core::plan::TIMER_LENGTHS
        .iter()
        .copied()
        .min_by_key(|length| length.abs_diff(own))
}

/// Edit for's places by number: only the mini deck and the watch keep an order.
fn device_name(device: i32) -> &'static str {
    match device {
        1 => "tablet",
        2 => "mini",
        4 => "pc",
        3 => "watch",
        _ => "",
    }
}

fn connect_pages_and_decks(window: &AppWindow) {
    window.on_add_page(on(window, |window| edit(window, true, Editor::add_page)));
    let weak = window.as_weak();
    window.on_rename_page(move |name| {
        if let Some(window) = weak.upgrade() {
            edit(&window, true, |editor| editor.rename_page(&name));
        }
    });
    window.on_remove_page(on(window, |window| {
        edit_with_undo(window, |_| "Page removed".into(), Editor::remove_page)
    }));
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
            // A drag moves past several tabs: one step at a time, so the page open follows
            edit(&window, true, |editor| {
                let step = by.signum() as isize;
                let mut at = index as usize;
                for done in 0..by.unsigned_abs() {
                    if let Err(problem) = editor.move_tab(at, step) {
                        // Dragged past the end: it stops at the end
                        return if done == 0 { Err(problem) } else { Ok(()) };
                    }
                    at = at.saturating_add_signed(step);
                }
                Ok(())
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
    window.on_add_deck(on(window, |window| edit(window, true, Editor::add_deck)));
    let weak = window.as_weak();
    window.on_add_deck_from(move |id, name, with_its_app| {
        if let Some(window) = weak.upgrade() {
            let found = LATEST.with(|latest| found(&latest.borrow()));
            edit(&window, true, |editor| {
                editor.add_deck_from(&id, &name, &found)?;
                if with_its_app {
                    editor.follow_its_app();
                }
                Ok(())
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
    window.on_remove_deck(on(window, |window| edit(window, true, Editor::remove_deck)));
}

/// All your decks (plan 6.59): ticking decks and removing the ticked ones.
fn connect_deck_list(window: &AppWindow) {
    let weak = window.as_weak();
    window.on_deck_tick(move |index| {
        let id = DESK.with(|desk| {
            let desk = desk.borrow();
            let decks = &desk.editor.as_ref()?.settings().profiles;
            Some(decks.get(usize::try_from(index).ok()?)?.id.clone())
        });
        if let (Some(window), Some(id)) = (weak.upgrade(), id) {
            edit(&window, true, |editor| {
                editor.tick_deck(&id);
                Ok(())
            });
        }
    });
    window.on_decks_remove(on(window, |window| {
        let words = |editor: &Editor| {
            let gone: Vec<String> = editor
                .settings()
                .profiles
                .iter()
                .filter(|deck| editor.is_ticked(&deck.id))
                .map(|deck| deck.name.clone())
                .collect();
            super::bulk::removed_words(&gone, "decks")
        };
        edit_with_undo(window, words, Editor::remove_ticked_decks);
    }));
}

/// Comes up by itself: when a deck shows on the phones.
fn connect_comes_up(window: &AppWindow, engine: &Engine) {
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
