//! The PC app's Windows parts. Everything here sits behind a small interface in
//! `deck-app` with a fake, so the app's tests run on Linux (CLAUDE.md).

pub mod apps;
pub mod clock;
pub mod effects;
pub mod float;
pub mod frame;
pub mod keys;
pub mod load;
pub mod media;
pub mod mic;
pub mod rest;
pub mod tray;
pub mod usage;
pub mod voicemeeter;
pub mod volume;

#[cfg(windows)]
pub mod hotkeys;
#[cfg(windows)]
pub mod laptop;
pub mod startup;
