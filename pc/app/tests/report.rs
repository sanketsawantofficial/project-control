//! Report a problem: the person's words, the versions, and what the app noted, with names
//! hidden; and the same questions as GitHub's form and the phone.

use deck_app::report::{text, DID, HAPPENED};
use deck_app::view::{LogEntry, View};

fn noted() -> View {
    let mut view = View::default();
    view.obs.connected = true;
    view.obs.version = "31.1.0".into();
    view.log = vec![LogEntry {
        at: 0,
        what: "Asha's Pixel joined".into(),
        who: "Asha's Pixel".into(),
        tone: "ok",
    }];
    view
}

#[test]
fn a_report_has_the_persons_words_the_versions_and_what_was_noted() {
    let report = text("Opened Edit deck", " A key went missing ", true, &noted());
    assert!(report.starts_with(&format!(
        "{DID}\nOpened Edit deck\n\n{HAPPENED}\nA key went missing\n"
    )));
    assert!(report.contains(deck_core::VERSION));
    assert!(report.contains("OBS: 31.1.0, connected"));
    assert!(report.contains("Phones: 0 paired, 0 connected"));
    assert!(report.contains("Phone 1 joined"));
    assert!(!report.contains("Asha"), "{report}");
}

#[test]
fn what_the_app_noted_stays_out_when_you_say_so() {
    let report = text("", "It froze", false, &noted());
    assert!(!report.contains("joined"), "{report}");
    assert!(report.contains("(left empty)"));
}

#[test]
fn the_questions_are_the_ones_on_githubs_form() {
    let form = include_str!("../../../.github/ISSUE_TEMPLATE/problem.yml");
    for question in [DID, HAPPENED, "Where?", "Version", "Error report"] {
        assert!(form.contains(&format!("label: {question}")), "{question}");
    }
}
