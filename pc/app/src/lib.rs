//! The PC app without its window: everything the window shows and does, so all of it
//! is tested on any computer (`tests/engine.rs`). `main.rs` puts the Slint window on it.

pub mod chat_overlay;
pub mod crash;
pub mod editor;
pub mod engine;
pub mod find_action;
pub mod floats;
#[rustfmt::skip]
pub mod gallery;
pub mod help;
pub mod icon_groups;
pub mod icons;
pub mod laptop;
pub mod locked;
pub use deck_core::looks;
pub mod mic_light;
pub mod mini_deck;
pub mod network;
pub mod one_copy;
pub mod palette;
pub mod panel;
pub mod place;
pub mod report;
pub mod rest;
pub mod routine_editor;
pub mod setup;
pub mod shortcuts;
pub mod stats;
pub mod templates;
pub mod tips;
pub mod tray_alerts;
pub mod ui;
pub mod view;
pub mod words;

pub use engine::{Engine, ObsChoice, Options};
pub use view::View;
