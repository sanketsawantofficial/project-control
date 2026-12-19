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

/// A giveaway with these names in, on Twitch.
fn with(names: &[&str]) -> Giveaway {
    let mut g = Giveaway::start("!join", 0, &all(), 100);
    for name in names {
        g.hear(&line(name, "!join", "twitch"), &[], 101);
    }
    g
}

#[test]
fn first_name_picked_wins_on_the_spot_and_the_wheel_lands_on_it() {
    let mut g = with(&["Ana", "Ben", "Cy"]);
    let turn = g.spin_with(&[], "first", 1, 99, 200).unwrap();
    let giveaway::Turn::Won(winner) = turn else {
        panic!("first name picked wins");
    };
    let spin = g.spin.clone().unwrap();
    assert_eq!(spin.names[spin.target], winner.name);
    assert_eq!(spin.names.len(), 3);
    assert_eq!(spin.number, 1);
    assert!(!spin.out);
    assert_eq!(g.winners.len(), 1);
    assert!(g.open(), "a draw doesn't close entries");
    // Never the same winner twice
    g.spin_with(&[], "first", 1, 99, 210).unwrap();
    assert_eq!(g.spin.as_ref().unwrap().number, 2);
    assert_ne!(g.winners[0].entry, g.winners[1].entry);
}

#[test]
fn last_one_left_knocks_names_out_until_one_wins() {
    let mut g = with(&["Ana", "Ben", "Cy", "Di"]);
    let first = g.spin_with(&[], "last", 5, 7, 200).unwrap();
    assert!(matches!(first, giveaway::Turn::Out(_, 3)));
    assert!(!g.open(), "the first knock-out closes entries");
    assert!(g.winners.is_empty());
    assert!(matches!(
        g.spin_with(&[], "last", 8, 7, 210),
        Some(giveaway::Turn::Out(_, 2))
    ));
    let last = g.spin_with(&[], "last", 3, 7, 220).unwrap();
    let giveaway::Turn::OutAndWon(out, winner) = last else {
        panic!("two left: one out, one wins");
    };
    assert_ne!(out, winner);
    assert_eq!(g.winners.len(), 1);
    assert_eq!(g.winners[0].entry, winner);
    assert!(
        g.out.is_empty(),
        "a new round starts with everyone but the winner"
    );
    let spin = g.spin.clone().unwrap();
    assert!(spin.out);
    assert_eq!(spin.winner, Some(winner.clone()));
    // The next round leaves the winner out
    assert_eq!(g.still_in(&[]).count(), 3);
    assert!(g.still_in(&[]).all(|entry| *entry != winner));
}

#[test]
fn last_one_left_with_one_name_makes_them_the_winner() {
    let mut g = with(&["Ana"]);
    assert!(matches!(
        g.spin_with(&[], "last", 1, 1, 200),
        Some(giveaway::Turn::Won(_))
    ));
    assert!(g.spin_with(&[], "last", 1, 1, 210).is_none());
}

#[test]
fn a_big_giveaway_shows_24_names_and_still_picks_from_everyone() {
    let names: Vec<String> = (0..300).map(|n| format!("viewer{n}")).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut seen = std::collections::HashSet::new();
    for random in 0..400u64 {
        let mut g = with(&refs);
        g.spin_with(&[], "first", random * 104_729, random, 200);
        let spin = g.spin.unwrap();
        assert_eq!(spin.names.len(), giveaway::WHEEL_MAX);
        assert_eq!(spin.names[spin.target], g.winners[0].entry.name);
        seen.insert(g.winners[0].entry.name.clone());
    }
    assert!(
        seen.len() > 200,
        "winners come from the whole list, not the wheel's 24"
    );
}

#[test]
fn the_wheel_waits_while_it_turns() {
    let mut g = with(&["Ana", "Ben"]);
    g.spin_with(&[], "first", 1, 1, 200);
    assert!(g.spinning(6, 205));
    assert!(!g.spinning(6, 206));
    assert!(!g.spinning(3, 203));
}

#[test]
fn the_stream_page_gets_the_wheel_and_hides_after_five_minutes() {
    let mut g = with(&["Ana", "Ben", "Cy"]);
    let open = g.stream_json(&[], "first", 6, 150);
    assert_eq!(open["show"], true);
    assert_eq!(open["taking"], true);
    assert_eq!(open["pool"], 3);
    assert_eq!(open["names"].as_array().unwrap().len(), 3);
    assert!(open["spin"].is_null());
    assert!(open["hideIn"].is_null());
    g.spin_with(&[], "first", 2, 3, 200);
    g.end(210);
    let after = g.stream_json(&[], "first", 6, 260);
    assert_eq!(after["spin"]["ago"], 60);
    assert_eq!(after["winner"], g.winners[0].entry.name.as_str());
    assert_eq!(after["hideIn"], 250, "five minutes from the end");
    assert_eq!(g.stream_json(&[], "first", 6, 600)["show"], false);
    // Never-pick names stay off the wheel
    let kept = g.stream_json(&["Ana".to_string()], "first", 6, 260);
    assert!(kept["names"]
        .as_array()
        .unwrap()
        .iter()
        .all(|name| name != "Ana"));
}

#[test]
fn knocked_out_names_are_kept_with_the_giveaway() {
    let mut g = with(&["Ana", "Ben", "Cy"]);
    g.spin_with(&[], "last", 1, 1, 200);
    let back = Giveaway::from_json(&g.to_json()).unwrap();
    assert_eq!(back.out, g.out);
    assert!(back.spin.is_none(), "the spin itself isn't kept");
}

#[test]
fn win_modes_and_spin_lengths_clean_up() {
    assert_eq!(giveaway::clean_mode("last"), "last");
    assert_eq!(giveaway::clean_mode("random"), "first");
    assert_eq!(giveaway::clean_spin(10), 10);
    assert_eq!(giveaway::clean_spin(7), 6);
}
