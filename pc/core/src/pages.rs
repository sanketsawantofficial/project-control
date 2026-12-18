//! The PC app's pages (plan 6.108): one list that the sidebar, the top bar's page name,
//! the command palette and help all read, so a page is added, moved or hidden in one
//! place. A page of a module switched off is hidden everywhere at once; its data stays.

use crate::deck::Settings;
use crate::modules;

/// When a page shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shows {
    /// Every time: Home, Deck, Routines, Phones, Settings, About.
    Always,
    /// While this module is on (see `modules::MODULES`).
    Module(&'static str),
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
    /// At the end of the sidebar, with the profile, instead of at the top.
    pub end: bool,
    pub shows: Shows,
}

const fn page(id: &'static str, name: &'static str, icon: &'static str, shows: Shows) -> Page {
    Page {
        id,
        name,
        icon,
        group: "",
        end: false,
        shows,
    }
}

/// Every page, in the sidebar's order (docs/order.md).
pub const PAGES: [Page; 8] = [
    page("home", "Home", "home", Shows::Always),
    page("deck", "Deck", "deck", Shows::Always),
    page("sounds", "Sounds", "sound", Shows::Module("sounds")),
    // Streaming: each stream's chapters, clips and catches (plan 6.23)
    page("after", "Streaming", "live", Shows::Module("streaming")),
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

/// Whether this page shows with these settings.
pub fn shows(settings: &Settings, page: &Page) -> bool {
    match page.shows {
        Shows::Always => true,
        Shows::Module(module) => modules::is_on(settings, module),
    }
}

/// The pages that show with these settings, in order.
pub fn visible(settings: &Settings) -> Vec<&'static Page> {
    PAGES.iter().filter(|page| shows(settings, page)).collect()
}

/// The page a palette pick goes to: "page:deck" gives "deck"; anything else, or a page
/// that is hidden now, gives None.
pub fn picked(settings: &Settings, id: &str) -> Option<&'static Page> {
    let page = find(id.strip_prefix("page:")?)?;
    shows(settings, page).then_some(page)
}
