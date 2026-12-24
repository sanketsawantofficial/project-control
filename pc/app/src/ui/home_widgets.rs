//! Home's widgets and Arrange Home (final design): each mode keeps its own Home, built
//! from widgets that fit a third, two thirds or the whole row. Arranging moves, sizes,
//! adds and removes them; Panic can be moved, never removed; Reset puts back one mode's
//! starting Home only.

use chrono::{Datelike, Local, TimeZone};
use deck_core::deck::Settings;
use deck_core::modes::{self, Widget};
use slint::{ComponentHandle, Model, SharedString};

use super::{
    model, refresh, AppWindow, DayRow, GalleryItem, HomeCell, HomeChatLine, HomeRow, LightRow,
    WidgetsModel,
};
use crate::engine::Engine;
use crate::view::View;

/// The Home of a mode by id ("" for no mode); no mode's when that mode is gone.
pub fn home_of<'a>(settings: &'a Settings, mode: &str) -> &'a [Widget] {
    settings
        .modes
        .iter()
        .find(|each| !mode.is_empty() && each.id == mode)
        .map_or(&settings.home, |each| &each.home)
}

fn home_mut<'a>(settings: &'a mut Settings, mode: &str) -> &'a mut Vec<Widget> {
    let at = settings
        .modes
        .iter()
        .position(|each| !mode.is_empty() && each.id == mode);
    match at {
        Some(at) => &mut settings.modes[at].home,
        None => &mut settings.home,
    }
}

/// What Home's own words say, for which widgets show.
pub struct Now {
    pub live: bool,
    /// OBS's figures are there (while live, or kept just after)
    pub figures: bool,
    /// A last stream is kept
    pub last: bool,
}

/// Whether a widget shows now. While arranging, all do. The live timer, the figures and
/// Panic wait for the stream, the last stream for one to keep; Chat and the show plan go
/// with their modules.
fn shows(kind: &str, view: &View, now: &Now, arranging: bool) -> bool {
    if arranging {
        return true;
    }
    match kind {
        "live" | "panic" => now.live,
        "health" => now.live || now.figures,
        "last" => now.last,
        // The check is OBS's: with Streaming off and no OBS there's nothing to wait for
        "check" => {
            now.live || view.obs.connected || deck_core::modules::shows(&view.settings, "obs")
        }
        "chat" => deck_core::modules::shows(&view.settings, "chat"),
        "plan" => deck_core::modules::shows(&view.settings, "plan"),
        // Without a calendar the card waits (final design)
        "tomorrow" => !view.settings.calendar_link.is_empty(),
        _ => true,
    }
}

fn cell(home: &[Widget], index: usize) -> HomeCell {
    let widget = &home[index];
    HomeCell {
        kind: widget.kind.as_str().into(),
        name: modes::widget_name(&widget.kind).into(),
        size: widget.size.as_str().into(),
        index: index as i32,
        first: index == 0,
        last: index + 1 == home.len(),
    }
}

/// Fill Home's rows and widgets: the Home being arranged, or the one for the mode on now.
pub fn fill(window: &AppWindow, view: &View, now: &Now) {
    start_on(window, view);
    let arranging = window.get_home_arranging();
    let mode = if arranging {
        window.get_home_arrange_mode().to_string()
    } else {
        view.mode.clone().unwrap_or_default()
    };
    let home = home_of(&view.settings, &mode);
    let shown: Vec<usize> = (0..home.len())
        .filter(|&at| shows(&home[at].kind, view, now, arranging))
        .collect();
    let sizes: Vec<&str> = shown.iter().map(|&at| home[at].size.as_str()).collect();
    let blank = || HomeCell {
        kind: SharedString::new(),
        name: SharedString::new(),
        size: SharedString::new(),
        index: -1,
        first: false,
        last: false,
    };
    let fresh: Vec<HomeRow> = modes::rows(&sizes, true)
        .into_iter()
        .map(|row| {
            let cells: Vec<HomeCell> = row.iter().map(|&at| cell(home, shown[at])).collect();
            let used: u32 = row.iter().map(|&at| modes::units(sizes[at])).sum();
            HomeRow {
                a: cells.first().cloned().unwrap_or_else(blank),
                b: cells.get(1).cloned().unwrap_or_else(blank),
                c: cells.get(2).cloned().unwrap_or_else(blank),
                count: cells.len() as i32,
                spare: (modes::ROW - used.min(modes::ROW)) as i32,
            }
        })
        .collect();
    window.set_home_rows(refresh(window.get_home_rows(), fresh));
    let flat: Vec<HomeCell> = shown.iter().map(|&at| cell(home, at)).collect();
    window.set_home_cells(refresh(window.get_home_cells(), flat));
    window.set_home_widgets(widgets(view));
    if arranging {
        let mut names = vec![SharedString::from("No mode")];
        let mut ids = vec![SharedString::new()];
        for each in &view.settings.modes {
            names.push(each.name.as_str().into());
            ids.push(each.id.as_str().into());
        }
        let name = view
            .settings
            .modes
            .iter()
            .find(|each| each.id == mode)
            .map_or("No mode".to_string(), |each| format!("{} mode", each.name));
        window.set_home_arrange_name(name.into());
        window.set_home_arrange_names(model(names));
        window.set_home_arrange_ids(model(ids));
        window.set_home_gallery(model(
            modes::gallery(home)
                .into_iter()
                .filter(|kind| match *kind {
                    "chat" => deck_core::modules::shows(&view.settings, "chat"),
                    "plan" => deck_core::modules::shows(&view.settings, "plan"),
                    _ => true,
                })
                .map(|kind| GalleryItem {
                    kind: kind.into(),
                    name: modes::widget_name(kind).into(),
                })
                .collect(),
        ));
    }
}

/// What the widgets show: the mini deck's keys, the chat, the plan, the song, notes and
/// the week. Everything here stays on this PC.
pub fn widgets(view: &View) -> WidgetsModel {
    let keys = crate::mini_deck::keys(view);
    let chat: Vec<HomeChatLine> = view
        .chat
        .iter()
        .rev()
        .take(4)
        .rev()
        .map(|line| HomeChatLine {
            name: line.name.as_str().into(),
            text: line.text.as_str().into(),
        })
        .collect();
    let (plan_now, plan_next, plan_note) = plan_words(view);
    // Nothing playing (final design): the last thing played, with Play
    let (song, song_note) = match (&view.song, &view.last_song) {
        (Some(_), _) => (deck_core::hub::song_words(view.song.as_ref()).0, ""),
        (None, Some(last)) => (
            format!("Last played: {}", deck_core::hub::song_words(Some(last)).0),
            "Nothing is playing now. Play picks it up in its app, if it's still open.",
        ),
        (None, None) => (
            "Nothing playing".to_string(),
            "Play something in any music app Windows can see, then it shows here.",
        ),
    };
    let (week, week_sub) = week_words(view, Local::now());
    WidgetsModel {
        keys: model(super::deck::key_tiles(&keys, view)),
        deck_keys: model(super::deck::key_tiles(&first_page_keys(view), view)),
        wide_hide_figures: view.settings.wide_hidden.iter().any(|c| c == "figures"),
        wide_hide_deck: view.settings.wide_hidden.iter().any(|c| c == "deck"),
        wide_hide_chat: view.settings.wide_hidden.iter().any(|c| c == "chat"),
        deck_name: view.settings.profile().name.as_str().into(),
        chat: model(chat),
        chat_note: "Messages from your Twitch, YouTube or Kick chat show here while you're live."
            .into(),
        plan_now: plan_now.into(),
        plan_next: plan_next.into(),
        plan_note: plan_note.into(),
        song: song.into(),
        song_note: song_note.into(),
        song_playing: view.song.is_some(),
        notes: view.settings.notes.as_str().into(),
        week: week.into(),
        week_sub: week_sub.into(),
        scene: SharedString::new(),
        lights: model(light_rows(view)),
        lights_set_up: lights_set_up(&view.settings),
        tomorrow: model(day_rows(view, Local::now())),
        tomorrow_note: tomorrow_note(view, Local::now()).into(),
        calendar_set: !view.settings.calendar_link.is_empty(),
        call_app: view.state["call"]["app"]
            .as_str()
            .unwrap_or_default()
            .into(),
        call_line: call_line(view).into(),
        today_calls: model(today_call_rows(view, Local::now())),
    }
}

/// The wide screen's deck column (final design): the deck in use's first page, every key.
fn first_page_keys(view: &View) -> Vec<deck_core::deck::Key> {
    view.settings
        .profile()
        .pages
        .first()
        .map(|page| page.keys.clone())
        .unwrap_or_default()
}

/// This call's line (final design, Home in a meeting): since when the call program has
/// been open; empty with no call.
pub fn call_line(view: &View) -> String {
    use chrono::TimeZone;
    let call = &view.state["call"];
    let Some(app) = call["app"].as_str() else {
        return String::new();
    };
    match call["since"]
        .as_i64()
        .and_then(|since| Local.timestamp_opt(since, 0).single())
    {
        Some(at) => format!("{app}, open since {}", deck_core::times::of(&at)),
        None => format!("{app} is open"),
    }
}

/// Today's calls from the calendar, five at most.
pub fn today_call_rows(view: &View, now: chrono::DateTime<Local>) -> Vec<DayRow> {
    deck_core::calendar::today_calls(&view.calendar, now)
        .into_iter()
        .take(5)
        .map(|event| DayRow {
            time: deck_core::calendar::clock(event.start).into(),
            title: event.title.as_str().into(),
            call: true,
        })
        .collect()
}

/// Tomorrow's events, five at most: "All day" or the time, and the title.
pub fn day_rows(view: &View, now: chrono::DateTime<Local>) -> Vec<DayRow> {
    deck_core::calendar::tomorrow(&view.calendar, now)
        .into_iter()
        .take(5)
        .map(|event| DayRow {
            time: if event.all_day {
                "All day".into()
            } else {
                deck_core::calendar::clock(event.start).into()
            },
            title: event.title.as_str().into(),
            call: event.call,
        })
        .collect()
}

/// The Tomorrow card's line: how to add a calendar, what went wrong, a free day, or how
/// many more there are.
pub fn tomorrow_note(view: &View, now: chrono::DateTime<Local>) -> String {
    if view.settings.calendar_link.is_empty() {
        return "Add your calendar's private link in Settings › Other apps to see tomorrow here."
            .into();
    }
    if view.calendar_read == 0 && view.calendar_problem.is_empty() {
        return "Reading your calendar…".into();
    }
    let count = deck_core::calendar::tomorrow(&view.calendar, now).len();
    if !view.calendar_problem.is_empty() && view.calendar_read == 0 {
        return view.calendar_problem.clone();
    }
    match count {
        0 => "Nothing on your calendar tomorrow.".into(),
        1..=5 => String::new(),
        more => format!("{} more tomorrow.", more - 5),
    }
}

/// Whether a light is set up in Settings › Other apps: an Elgato light, or a paired Hue
/// Bridge.
pub fn lights_set_up(settings: &Settings) -> bool {
    let has = |name: &str| {
        settings
            .connections
            .get(name)
            .is_some_and(|at| !at.trim().is_empty())
    };
    has("elgato") || (has("hue") && has("hue.token"))
}

/// The Lights card's rows: "On, 60%" or "Off" only as each light said at the last look.
pub fn light_rows(view: &View) -> Vec<LightRow> {
    view.lights
        .iter()
        .map(|light| LightRow {
            app: light.app.as_str().into(),
            room: light.room.as_str().into(),
            name: light.name.as_str().into(),
            words: if !light.problem.is_empty() {
                light.problem.as_str().into()
            } else if light.on {
                format!("On, {}%", light.level).into()
            } else {
                "Off".into()
            },
            on: light.on,
            answered: light.problem.is_empty(),
        })
        .collect()
}

fn part_words(part: &deck_core::plan::Part) -> String {
    format!("{} · {} min", part.name, part.minutes)
}

/// The show plan's part running and the next one, or what to do when none runs.
pub fn plan_words(view: &View) -> (String, String, String) {
    let plan = &view.settings.plan;
    if plan.is_empty() {
        return (
            String::new(),
            String::new(),
            "No plan yet. Add its parts on the Show plan page.".into(),
        );
    }
    match view.state["planRun"]["index"]
        .as_u64()
        .map(|at| at as usize)
    {
        Some(at) if at < plan.len() => (
            part_words(&plan[at]),
            plan.get(at + 1).map(part_words).unwrap_or_default(),
            if at + 1 == plan.len() {
                "This is the last part.".into()
            } else {
                String::new()
            },
        ),
        _ => (
            String::new(),
            part_words(&plan[0]),
            "Not running. Start it from the Show plan page or a key.".into(),
        ),
    }
}

/// "2 streams this week, 3 h 20 min on air": shows since Monday on this PC's clock.
pub fn week_words(view: &View, now: chrono::DateTime<Local>) -> (String, String) {
    let monday =
        now.date_naive() - chrono::Days::new(u64::from(now.weekday().num_days_from_monday()));
    let since = Local
        .from_local_datetime(&monday.and_hms_opt(0, 0, 0).unwrap_or_default())
        .earliest()
        .map_or(0, |at| at.timestamp());
    let shows: Vec<_> = view
        .recaps
        .iter()
        .filter(|recap| recap.started >= since)
        .collect();
    if shows.is_empty() {
        return (
            "No streams yet this week".into(),
            "Each show you finish adds to this line. It stays on this PC.".into(),
        );
    }
    let seconds: i64 = shows
        .iter()
        .map(|recap| recap.ended.unwrap_or(now.timestamp()) - recap.started)
        .filter(|seconds| *seconds > 0)
        .sum();
    let minutes = seconds / 60;
    let length = if minutes >= 60 {
        format!("{} h {} min", minutes / 60, minutes % 60)
    } else {
        format!("{minutes} min")
    };
    let count = if shows.len() == 1 {
        "1 stream".to_string()
    } else {
        format!("{} streams", shows.len())
    };
    (
        format!("{count} this week, {length} on air"),
        "Counted on this PC only.".into(),
    )
}

/// Arrange Home's buttons, the Quick keys, Now playing and Notes.
pub fn connect(window: &AppWindow, engine: &Engine) {
    let weak = window.as_weak();
    window.on_home_arrange(move |on| {
        if let Some(window) = weak.upgrade() {
            window.set_home_arranging(on);
            super::draw_whole();
        }
    });
    let weak = window.as_weak();
    let showing = engine.clone();
    window.on_home_arrange_for(move |id| {
        if let Some(window) = weak.upgrade() {
            window.set_home_arrange_mode(id);
            let view = showing.snapshot();
            let home = window.get_home();
            let now = Now {
                live: home.live,
                figures: home.stats.row_count() > 0,
                last: !home.last_stream.is_empty(),
            };
            fill(&window, &view, &now);
        }
    });
    let editing = engine.clone();
    let weak = window.as_weak();
    let edit = move |change: &dyn Fn(&mut Vec<Widget>, &str) -> bool| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let mode = window.get_home_arrange_mode().to_string();
        editing.change_settings(|settings| {
            change(home_mut(settings, &mode), &mode);
        });
    };
    let edit = std::rc::Rc::new(edit);
    let moving = edit.clone();
    window.on_home_widget_move(move |index, by| {
        moving(&|home, _| modes::move_widget(home, index.max(0) as usize, by));
    });
    let sizing = edit.clone();
    window.on_home_widget_size(move |index, size| {
        sizing(&|home, _| modes::resize_widget(home, index.max(0) as usize, &size));
    });
    let removing = edit.clone();
    window.on_home_widget_remove(move |index| {
        removing(&|home, _| modes::remove_widget(home, index.max(0) as usize));
    });
    let adding = edit.clone();
    window.on_home_widget_add(move |kind| {
        adding(&|home, _| modes::add_widget(home, &kind));
    });
    let placing = edit.clone();
    window.on_home_widget_add_at(move |kind, index| {
        placing(&|home, _| modes::add_widget_at(home, &kind, index.max(0) as usize));
    });
    window.on_home_widget_reset(move || {
        edit(&|home, mode| {
            *home = modes::starting_home(mode);
            true
        });
    });
    let pressing = engine.clone();
    let weak = window.as_weak();
    // Home's This call sends its buttons as "call:hand", a wide screen's bar keys their new
    // level as "level:60:<key>", never a key's id
    window.on_home_run_key(move |id| {
        if let Some(what) = id.strip_prefix("call:") {
            pressing.call(what);
        } else if let Some((level, key)) = id
            .strip_prefix("level:")
            .and_then(|rest| rest.split_once(':'))
        {
            // The same as on the Deck page: a wheel notch comes as -1 or 101, one step
            match level.parse::<i32>() {
                Ok(..0) => pressing.step(key, -1),
                Ok(101..) => pressing.step(key, 1),
                Ok(level) => pressing.set_level(key, level as u8),
                Err(_) => {}
            }
        } else if let Some(column) = id.strip_prefix("wide:") {
            // A wide screen's column hidden or shown again
            let column = column.to_string();
            pressing.change_settings(move |settings| {
                if let Some(at) = settings.wide_hidden.iter().position(|c| *c == column) {
                    settings.wide_hidden.remove(at);
                } else {
                    settings.wide_hidden.push(column.clone());
                }
            });
        } else if let Some(window) = weak.upgrade() {
            super::press_or_ask(&window, &pressing, &id);
        }
    });
    let playing = engine.clone();
    window.on_home_play(move || playing.play_pause());
    let lighting = engine.clone();
    window.on_home_light(move |app, room, job| lighting.light(&app, &room, &job));
    let noting = engine.clone();
    window.on_home_notes(move |text| {
        let text: String = text.chars().take(2000).collect();
        noting.change_settings(|settings| settings.notes = text);
    });
}

/// When arranging starts, it opens on the Home shown now: the mode on now's.
fn start_on(window: &AppWindow, view: &View) {
    if !window.get_home_arranging() {
        window.set_home_arrange_mode(view.mode.clone().unwrap_or_default().into());
    }
}
