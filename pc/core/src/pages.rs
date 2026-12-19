//! The PC app's pages (plan 6.108): one list that the sidebar, the top bar's page name,
//! the command palette and help all read, so a page is added, moved or hidden in one
//! place. `shows` is the one check of whether a page shows: a page of a module or switch
//! turned off is hidden everywhere at once, and its data stays.
//!
//! A page can be a group (Streaming) with pages under it. A group is not a screen: opening
//! it opens the page under it last used, or its first. It shows while its module is on and
//! at least one page under it shows.

use crate::deck::Settings;
use crate::modules;

/// When a page shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shows {
    /// Every time: Home, Deck, Routines, Phones, Settings, About.
    Always,
    /// While this module is on (see `modules::MODULES`).
    Module(&'static str),
    /// While this finer switch and its module are on (see `modules::shows`).
    Switch(&'static str),
}

/// One page: its id (kept in the window's `page`), its name and where it sits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page {
    pub id: &'static str,
    /// Its name, in the sidebar, the top bar and "Go to …" in the palette.
    pub name: &'static str,
    /// The sidebar's icon, by name (the window turns it into a drawing).
    pub icon: &'static str,
    /// A small heading over this page and the ones after it ("Set up"), or "".
    pub group: &'static str,
    /// The group page it sits under ("streaming"), or "".
    pub parent: &'static str,
    /// At the end of the sidebar, with the profile, instead of at the top.
    pub end: bool,
    /// The page its group opens on the first time, before one was used (Chapters).
    pub start: bool,
    pub shows: Shows,
}

const fn page(id: &'static str, name: &'static str, icon: &'static str, shows: Shows) -> Page {
    Page {
        id,
        name,
        icon,
        group: "",
        parent: "",
        end: false,
        start: false,
        shows,
    }
}

/// Every page, in the sidebar's order (docs/order.md); a group's pages follow it.
pub const PAGES: [Page; 13] = [
    page("home", "Home", "home", Shows::Always),
    page("deck", "Deck", "deck", Shows::Always),
    page("sounds", "Sounds", "sound", Shows::Module("sounds")),
    // Streaming (plan 6.108): a group of the pages you use for a stream, in the order you
    // use them: before (Show plan), during (Chat, Giveaway), after (Chapters)
    page("streaming", "Streaming", "live", Shows::Module("streaming")),
    Page {
        parent: "streaming",
        ..page("plan", "Show plan", "plan", Shows::Switch("plan"))
    },
    Page {
        parent: "streaming",
        ..page("chat", "Chat", "chat", Shows::Switch("chat"))
    },
    // Giveaway (plan 7.8): entries from chat, so it shows while Chat does too
    Page {
        parent: "streaming",
        ..page("giveaway", "Giveaway", "gift", Shows::Switch("giveaway"))
    },
    // Chapters: each stream's chapters, clips and catches (plan 6.23); it keeps the id of
    // the page it was before, and the group opens on it the first time
    Page {
        parent: "streaming",
        start: true,
        ..page("after", "Chapters", "view-list", Shows::Switch("chapters"))
    },
    // Stats (final design, decided 19 Dec): is the stream healthy, and if not, why
    page("stats", "Stats", "stats", Shows::Always),
    page("routines", "Routines", "routines", Shows::Always),
    Page {
        group: "Set up",
        ..page("phones", "Phones", "phone", Shows::Always)
    },
    Page {
        end: true,
        ..page("settings", "Settings", "settings", Shows::Always)
    },
    Page {
        end: true,
        ..page("about", "About", "info", Shows::Always)
    },
];

/// The page with this id.
pub fn find(id: &str) -> Option<&'static Page> {
    PAGES.iter().find(|page| page.id == id)
}

/// The pages under a group, in order.
pub fn under(group: &str) -> impl Iterator<Item = &'static Page> + '_ {
    PAGES
        .iter()
        .filter(move |page| !group.is_empty() && page.parent == group)
}

/// Whether this page is a group with pages under it.
pub fn is_group(page: &Page) -> bool {
    under(page.id).next().is_some()
}

/// Its own module or switch, without its group's.
fn own(settings: &Settings, page: &Page) -> bool {
    match page.shows {
        Shows::Always => true,
        Shows::Module(module) => modules::is_on(settings, module),
        Shows::Switch(switch) => modules::shows(settings, switch),
    }
}

/// The one check of whether a page shows with these settings (plan 6.108): its module or
/// switch and its group's; a group, while at least one page under it shows.
pub fn shows(settings: &Settings, page: &Page) -> bool {
    if is_group(page) {
        return own(settings, page) && under(page.id).any(|inner| shows(settings, inner));
    }
    own(settings, page) && find(page.parent).is_none_or(|group| own(settings, group))
}

/// The pages that show with these settings, in order, groups with their pages.
pub fn visible(settings: &Settings) -> Vec<&'static Page> {
    PAGES.iter().filter(|page| shows(settings, page)).collect()
}

/// Its name as the top bar says it: "Streaming › Chapters" for a page in a group.
pub fn title(id: &str) -> String {
    match find(id) {
        Some(page) => match find(page.parent) {
            Some(group) => format!("{} › {}", group.name, page.name),
            None => page.name.to_string(),
        },
        None => String::new(),
    }
}

/// The screen that opens for this page id. A page that shows opens itself. A group opens
/// `last` when that is one of its pages and shows, else its start page, else its first page
/// that shows. A page that doesn't show opens the next page of its group that shows, going
/// round; with none, or a group with nothing showing, Home.
pub fn landing(settings: &Settings, id: &str, last: &str) -> &'static str {
    let Some(page) = find(id) else { return "home" };
    let group = if is_group(page) {
        page.id
    } else if shows(settings, page) {
        return page.id;
    } else {
        // Off: the next page of its group that shows, going round, else Home (plan 6.108)
        let pages: Vec<&Page> = under(page.parent).collect();
        let at = pages
            .iter()
            .position(|inner| inner.id == page.id)
            .unwrap_or(0);
        return pages
            .iter()
            .cycle()
            .skip(at + 1)
            .take(pages.len())
            .find(|inner| shows(settings, inner))
            .map_or("home", |inner| inner.id);
    };
    let open: Vec<&Page> = under(group)
        .filter(|inner| shows(settings, inner))
        .collect();
    open.iter()
        .find(|inner| inner.id == last)
        .or(open.iter().find(|inner| inner.start))
        .or(open.first())
        .map_or("home", |inner| inner.id)
}

/// The page a palette pick goes to: "page:deck" gives "deck"; anything else, or a page
/// that is hidden now, gives None. A group is returned as itself: `landing` says where it
/// opens.
pub fn picked(settings: &Settings, id: &str) -> Option<&'static Page> {
    let page = find(id.strip_prefix("page:")?)?;
    shows(settings, page).then_some(page)
}

/// The page a finer switch shows ("chat" shows Chat), for the Open beside it in Settings ›
/// Modules (plan 6.108). Chat on your screen and OBS Studio have no page of their own.
pub fn of_switch(switch: &str) -> Option<&'static Page> {
    PAGES
        .iter()
        .find(|page| matches!(page.shows, Shows::Switch(own) if own == switch))
}

/// Whether a link to this page lands somewhere else because it is off (plan 6.108): a page
/// that doesn't show now. A group isn't a place of its own, so it is never off here.
pub fn is_off(settings: &Settings, id: &str) -> bool {
    find(id).is_some_and(|page| !is_group(page) && !shows(settings, page))
}
