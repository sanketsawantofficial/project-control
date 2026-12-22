//! The PC app's brains, with no window and no Windows-only code, so every part runs
//! and is tested on any computer (docs/rebuild-architecture.md).

pub mod actions;
pub mod autoswitch;
pub mod calendar;
pub mod chat;
pub mod deck;
pub mod giveaway;
pub mod health;
pub mod hub;
pub mod import;
pub mod laptop;
pub mod levels;
pub mod link;
pub mod live;
pub mod looks;
pub mod micguard;
pub mod modes;
pub mod modules;
pub mod order;
pub mod pages;
pub mod pictures;
pub mod plan;
pub mod ppm;
pub mod precheck;
pub mod recap;
pub mod report;
pub mod routines;
pub mod runner;
pub mod season;
pub mod share;
pub mod sounds;
pub mod store;
pub mod suggest;
pub mod times;
pub mod tones;
pub mod usage;
pub mod web;

/// The product's name. Never written anywhere else in the code.
pub const APP_NAME: &str = env!("DECK_APP_NAME");
/// The product's version, the same for the PC app, the phone app and the website.
pub const VERSION: &str = env!("DECK_VERSION");
/// The download website.
pub const WEBSITE: &str = env!("DECK_WEBSITE");
/// Who makes it (plan 8.7).
pub const PUBLISHER: &str = env!("DECK_PUBLISHER");
