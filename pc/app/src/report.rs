//! Report a problem (plan 10.5): the person's own words, then what helps to find the cause,
//! as text for the clipboard. The questions are the ones GitHub's form and the phone ask
//! (.github/ISSUE_TEMPLATE/problem.yml), so a report reads the same wherever it's pasted.
//! Nothing is sent by itself, and phone names and the person's own folder are hidden.

use crate::view::View;

/// The questions, the same in both apps and on GitHub's form.
pub const DID: &str = "What did you do?";
pub const HAPPENED: &str = "What happened?";

/// The newest lines of What happened a report takes: enough for the last hour or so.
const LINES: usize = 60;

/// The report. `with_log`: what the app noted goes in too.
pub fn text(did: &str, happened: &str, with_log: bool, view: &View) -> String {
    let said = |words: &str| match words.trim() {
        "" => "(left empty)".to_string(),
        words => words.to_string(),
    };
    let mut text = format!(
        "{DID}\n{}\n\n{HAPPENED}\n{}\n\nWhere?\nThe PC app\n\nVersion\n{} {} on {}\n",
        said(did),
        said(happened),
        deck_core::APP_NAME,
        deck_core::VERSION,
        std::env::consts::OS,
    );
    text.push_str(&match (view.obs.connected, view.obs.version.as_str()) {
        (true, "") => "OBS: connected\n".to_string(),
        (true, version) => format!("OBS: {version}, connected\n"),
        (false, _) => "OBS: not connected\n".to_string(),
    });
    let here = view.phones.iter().filter(|phone| phone.connected).count();
    text.push_str(&format!(
        "Phones: {} paired, {here} connected\n",
        view.phones.len()
    ));
    if with_log {
        text.push_str("\nError report\n");
        if let Some(crash) = &view.crash {
            text.push_str(crash.trim());
            text.push_str("\n\n");
        }
        let newest = &view.log[..view.log.len().min(LINES)];
        text.push_str(crate::engine::logs_text(newest).trim());
        text.push('\n');
    }
    crate::crash::private(&text)
}
