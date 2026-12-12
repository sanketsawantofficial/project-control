use deck_app::tips::{unseen, TIPS};

#[test]
fn a_tip_shows_once_and_never_in_first_run_or_while_live() {
    let all = unseen(&[], true, false);
    assert_eq!(all.len(), TIPS.len());
    let seen = vec!["deck".to_string()];
    assert!(unseen(&seen, true, false)
        .iter()
        .all(|(page, _, _)| *page != "deck"));
    assert!(
        unseen(&[], false, false).is_empty(),
        "first run teaches by itself"
    );
    assert!(unseen(&[], true, true).is_empty(), "nothing new while live");
}
