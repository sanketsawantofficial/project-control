//! Streaming › Giveaway (plan 7.8): the page's words, and its buttons.

use super::*;

use deck_core::giveaway::{clean_keyword, MINUTES};
use deck_core::hub::{giveaway_platforms, never_pick};

pub(super) fn show_giveaway(window: &AppWindow, view: &View) {
    let search = window.get_giveaway_search();
    let g = words::giveaway(view, search.as_str(), Local::now());
    let same = GIVEAWAY_SHOWN.with(|shown| shown.borrow().as_ref() == Some(&g));
    if same {
        return;
    }
    window.set_giveaway(GiveawayModel {
        open: g.open,
        left: g.left.as_str().into(),
        count: i32::try_from(g.count).unwrap_or(i32::MAX),
        count_words: g.count_words.as_str().into(),
        keyword: g.keyword.as_str().into(),
        minutes: g.minutes.as_str().into(),
        twitch: g.twitch,
        youtube: g.youtube,
        kick: g.kick,
        announcement: g.announcement.as_str().into(),
        waiting: g.waiting.as_str().into(),
        fix: g.fix.as_str().into(),
        entries: model(
            g.entries
                .iter()
                .map(|(name, site, platform)| GiveawayEntry {
                    name: name.as_str().into(),
                    site: site.as_str().into(),
                    platform: platform.as_str().into(),
                })
                .collect(),
        ),
        more: g.more.as_str().into(),
        winner: g.winner.as_str().into(),
        winner_site: g.winner_site.as_str().into(),
        winner_of: g.winner_of.as_str().into(),
        winner_answer: g.winner_answer.as_str().into(),
        can_draw: g.can_draw,
        draw_note: g.draw_note.as_str().into(),
        never: model(g.never.iter().map(|n| n.as_str().into()).collect()),
        note: g.note.as_str().into(),
        past: model(
            g.past
                .iter()
                .map(|(when, keyword, entries, winners)| GiveawayPast {
                    when: when.as_str().into(),
                    keyword: keyword.as_str().into(),
                    entries: entries.as_str().into(),
                    winners: winners.as_str().into(),
                })
                .collect(),
        ),
    });
    GIVEAWAY_SHOWN.with(|shown| *shown.borrow_mut() = Some(g));
}

/// Shows the page again from the latest view, as after a search.
fn reshow(weak: &slint::Weak<AppWindow>) {
    if let Some(window) = weak.upgrade() {
        LATEST.with(|latest| show_giveaway(&window, &latest.borrow()));
    }
}

/// "None", "1 minute", "2 minutes"… as Select shows them, back to minutes.
fn minutes_of(words: &str) -> Option<u32> {
    if words == "None" {
        return Some(0);
    }
    let n = words.split_whitespace().next()?.parse::<u32>().ok()?;
    MINUTES.contains(&n).then_some(n)
}

pub(super) fn connect_giveaway(window: &AppWindow, engine: &Engine) {
    let doing = engine.clone();
    window.on_giveaway_start(move || doing.giveaway_do("start"));
    let doing = engine.clone();
    window.on_giveaway_draw(move || doing.giveaway_do("draw"));
    let doing = engine.clone();
    window.on_giveaway_end(move || doing.giveaway_do("end"));
    let doing = engine.clone();
    window.on_giveaway_remove(move |name, platform| doing.giveaway_remove(&name, &platform));
    let doing = engine.clone();
    window.on_giveaway_keyword(move |typed| {
        change_setting(&doing, |s| {
            s.giveaway_keyword = clean_keyword(&typed);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_giveaway_minutes(move |words| {
        if let Some(minutes) = minutes_of(&words) {
            change_setting(&doing, |s| {
                s.giveaway_minutes = minutes;
                Ok(())
            })
        }
    });
    let doing = engine.clone();
    window.on_giveaway_site(move |site, on| {
        change_setting(&doing, |s| {
            let mut sites = giveaway_platforms(s);
            sites.retain(|kept| *kept != site.as_str());
            if on {
                sites.push(site.to_string());
            }
            if sites.is_empty() {
                return Err("A giveaway needs at least one site to take entries from".into());
            }
            sites.sort();
            s.giveaway_platforms = sites;
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_giveaway_copy_announcement(move || {
        let text = GIVEAWAY_SHOWN.with(|shown| {
            shown
                .borrow()
                .as_ref()
                .map(|g| g.announcement.clone())
                .unwrap_or_default()
        });
        if !text.is_empty() {
            doing.giveaway_copy(&text, "Copied. Say or paste it in chat.");
        }
    });
    let doing = engine.clone();
    window.on_giveaway_copy_winner(move || {
        let name = GIVEAWAY_SHOWN.with(|shown| {
            shown
                .borrow()
                .as_ref()
                .map(|g| g.winner.clone())
                .unwrap_or_default()
        });
        if !name.is_empty() {
            doing.giveaway_copy(&name, "Winner's name copied");
        }
    });
    let doing = engine.clone();
    window.on_giveaway_add_never(move |typed| {
        let name = typed.trim().trim_start_matches('@').to_string();
        if name.is_empty() {
            return;
        }
        change_setting(&doing, |s| {
            let mut never = never_pick(s);
            if !deck_core::giveaway::never_picks(&never, &name) {
                never.push(name.chars().take(40).collect());
            }
            s.giveaway_never = Some(never);
            Ok(())
        })
    });
    let doing = engine.clone();
    window.on_giveaway_remove_never(move |name| {
        change_setting(&doing, |s| {
            let mut never = never_pick(s);
            never.retain(|kept| *kept != name.as_str());
            s.giveaway_never = Some(never);
            Ok(())
        })
    });
    let weak = window.as_weak();
    window.on_giveaway_searched(move |_| reshow(&weak));
    // The time left counts down while a giveaway is open
    let weak = window.as_weak();
    let ticking = slint::Timer::default();
    ticking.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_secs(1),
        move || {
            let open = GIVEAWAY_SHOWN.with(|shown| {
                shown
                    .borrow()
                    .as_ref()
                    .is_some_and(|g| g.open && !g.left.is_empty())
            });
            if open {
                reshow(&weak);
            }
        },
    );
    GIVEAWAY_TICK.with(|tick| *tick.borrow_mut() = Some(ticking));
}

#[cfg(test)]
mod tests {
    use super::minutes_of;

    #[test]
    fn the_time_limit_reads_back_from_its_words() {
        assert_eq!(minutes_of("None"), Some(0));
        assert_eq!(minutes_of("1 minute"), Some(1));
        assert_eq!(minutes_of("10 minutes"), Some(10));
        assert_eq!(minutes_of("3 minutes"), None);
        assert_eq!(minutes_of("soon"), None);
    }
}
