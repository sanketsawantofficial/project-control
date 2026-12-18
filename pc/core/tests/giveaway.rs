//! Giveaways from chat (plan 7.8): entries, the draw and keeping them.

use deck_core::chat::Line;
use deck_core::giveaway::{self, Giveaway};

fn line(name: &str, text: &str, platform: &str) -> Line {
    Line {
        name: name.into(),
        text: text.into(),
        color: String::new(),
        platform: platform.into(),
        paid: false,
    }
}

fn all() -> Vec<String> {
    vec!["twitch".into(), "youtube".into(), "kick".into()]
}

#[test]
fn one_entry_per_name_per_site_with_the_keyword_in_any_letter_case() {
    let mut g = Giveaway::start("!join", 0, &all(), 100);
    assert!(g.hear(&line("Ana", "!join", "twitch"), &[], 101));
    assert!(
        !g.hear(&line("ana", "!JOIN please", "twitch"), &[], 102),
        "the same name again"
    );
    assert!(
        g.hear(&line("Ana", "!Join", "youtube"), &[], 103),
        "another site is another person"
    );
    assert!(
        !g.hear(&line("Ben", "I want to !join", "twitch"), &[], 104),
        "the keyword comes first"
    );
    assert!(!g.hear(&line("Cy", "hello", "kick"), &[], 105));
    assert_eq!(g.entries.len(), 2);
    assert!(g.remove("ANA", "twitch"));
    assert_eq!(g.entries.len(), 1);
}

#[test]
fn entries_stop_at_end_and_at_the_time_limit_and_only_from_its_sites() {
    let mut g = Giveaway::start("!in", 1, &["kick".into()], 1_000);
    assert!(
        !g.hear(&line("Ana", "!in", "twitch"), &[], 1_001),
        "Twitch isn't picked"
    );
    assert!(g.hear(&line("Ana", "!in", "kick"), &[], 1_010));
    assert_eq!(g.left(1_010), Some(50));
    assert!(
        !g.hear(&line("Ben", "!in", "kick"), &[], 1_060),
        "time is up"
    );
    assert!(g.open(), "it waits for End");
    g.end(1_070);
    assert!(!g.open());
    assert_eq!(g.left(1_080), None);
    let mut h = Giveaway::start("", 0, &[], 5);
    assert_eq!(h.keyword, "!join", "an empty keyword is the default");
    assert_eq!(h.platforms, all(), "no site picked is every site");
    h.end(6);
    assert!(
        !h.hear(&line("Ana", "!join", "twitch"), &[], 7),
        "no entries after End"
    );
}

#[test]
fn never_pick_names_never_enter_and_are_never_drawn() {
    let never = vec!["Nightbot".to_string(), "@MyChannel".into()];
    let mut g = Giveaway::start("!join", 0, &all(), 0);
    assert!(!g.hear(&line("nightbot", "!join", "twitch"), &never, 1));
    assert!(!g.hear(&line("mychannel", "!join", "twitch"), &never, 1));
    g.hear(&line("Ana", "!join", "twitch"), &[], 1);
    g.hear(&line("Ben", "!join", "twitch"), &[], 1);
    // Ben goes on the list after entering: still never drawn
    let never = vec!["ben".to_string()];
    for random in 0..50u64 {
        let mut copy = g.clone();
        assert_eq!(
            copy.draw_with(&never, random * 7_919, 2).unwrap().name,
            "Ana"
        );
    }
}

#[test]
fn draw_again_never_repeats_and_stops_when_everyone_is_drawn() {
    let mut g = Giveaway::start("!join", 0, &all(), 0);
    for name in ["Ana", "Ben", "Cy"] {
        g.hear(&line(name, "!join", "twitch"), &[], 1);
    }
    let mut drawn = Vec::new();
    for _ in 0..3 {
        drawn.push(g.draw(&[], 2).expect("someone left").name);
    }
    drawn.sort();
    assert_eq!(drawn, ["Ana", "Ben", "Cy"]);
    assert!(g.draw(&[], 3).is_none());
    assert!(
        Giveaway::start("!join", 0, &all(), 0)
            .draw(&[], 1)
            .is_none(),
        "nobody entered"
    );
}

#[test]
fn the_draw_is_even_over_ten_thousand_draws() {
    let mut g = Giveaway::start("!join", 0, &all(), 0);
    for name in ["A", "B", "C", "D", "E"] {
        g.hear(&line(name, "!join", "twitch"), &[], 1);
    }
    let mut counts = std::collections::BTreeMap::new();
    for _ in 0..10_000 {
        let mut copy = g.clone();
        *counts.entry(copy.draw(&[], 2).unwrap().name).or_insert(0) += 1;
    }
    for (name, count) in counts {
        // 2,000 each on average; 1,800 to 2,200 holds far beyond chance
        assert!(
            (1_800..=2_200).contains(&count),
            "{name} drawn {count} times"
        );
    }
}

#[test]
fn the_winner_s_next_lines_show_they_are_there() {
    let mut g = Giveaway::start("!join", 0, &all(), 0);
    g.hear(&line("Ana", "!join", "twitch"), &[], 1);
    g.draw(&[], 10);
    assert!(g.hear(&line("ana", "I'm here!", "twitch"), &[], 22));
    assert_eq!(g.winners[0].answers, [(12, "I'm here!".to_string())]);
}

#[test]
fn an_open_giveaway_comes_back_after_a_restart_and_only_twenty_are_kept() {
    let folder = std::env::temp_dir().join(format!("giveaways-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let mut open = Giveaway::start("!join", 5, &all(), 50);
    open.hear(&line("Ana", "!join", "kick"), &[], 51);
    open.draw(&[], 52);
    giveaway::save(&folder, &open).unwrap();
    for started in 0..25 {
        let mut old = Giveaway::start("!old", 0, &all(), started);
        old.end(started);
        giveaway::save(&folder, &old).unwrap();
    }
    let kept = giveaway::load_all(&folder);
    assert_eq!(kept.len(), giveaway::KEEP);
    assert_eq!(kept[0], open, "the newest, still open, exactly as it was");
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), giveaway::KEEP);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn the_announcement_says_how_to_enter_and_twitch_s_line() {
    assert_eq!(
        Giveaway::announcement("!join", 2, false, ""),
        "Type !join to enter. Ends in 2 minutes."
    );
    assert_eq!(
        Giveaway::announcement("!win", 0, true, "Sam"),
        "Type !win to enter. This is a promotion by Sam. Twitch does not sponsor or endorse this promotion and is not responsible for it."
    );
}
