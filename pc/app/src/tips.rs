//! First-time tips (plan 6.73): one short box the first time each page opens, closed for
//! good with Got it. Never during the first run and never while a stream is live; Settings ›
//! System › Show tips again brings them back. Tips at the point of use, not a tour up front
//! (Nielsen Norman Group on onboarding; Fluent 2's teaching pop-over).

/// A page's tip: (page, title, words).
pub const TIPS: [(&str, &str, &str); 6] = [
    (
        "home",
        "Home shows what matters now",
        "OBS, your mic and your phones at a glance. When something needs you, it shows here first.",
    ),
    (
        "deck",
        "Your deck is what your phone shows",
        "Edit deck to add keys, drag them into place and pick what each one does. Your phones get each change by themselves.",
    ),
    (
        "sounds",
        "Your own sounds, on your phone",
        "Add sound files from this PC; they stay here. Put a sound on a key to play it from your phone.",
    ),
    (
        "after",
        "Chapters sits under Streaming",
        "Each stream's chapters, clips and catches. Click Streaming in the sidebar to show or hide the pages in it.",
    ),
    (
        "routines",
        "Routines run keys for you",
        "When a program opens, at a time, or when you go live: pick when, then the keys to run.",
    ),
    (
        "phones",
        "Pair a phone in a minute",
        "Add a phone shows a code to scan. Remove a phone here and it stops working at once.",
    ),
];

/// The tips still to show: none during the first run or while live.
pub fn unseen<'a>(seen: &[String], welcomed: bool, live: bool) -> Vec<(&'a str, &'a str, &'a str)> {
    if !welcomed || live {
        return Vec::new();
    }
    TIPS.iter()
        .filter(|(page, _, _)| !seen.iter().any(|done| done == page))
        .copied()
        .collect()
}
