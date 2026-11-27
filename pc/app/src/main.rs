//! The PC app's window. Everything it does lives in deck-core; this file only shows it.

// No console window behind the app on Windows, in a release build
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    if std::env::args().any(|arg| arg == "--version") {
        println!("{} {}", deck_core::APP_NAME, deck_core::VERSION);
        return Ok(());
    }
    let window = AppWindow::new()?;
    window.set_app_name(deck_core::APP_NAME.into());
    window.set_version(deck_core::VERSION.into());
    window.run()
}
