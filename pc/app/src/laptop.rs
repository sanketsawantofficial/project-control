//! The PC itself on Windows, from `deck-system`: shortcuts, media keys, typing, programs,
//! websites, locking. Sounds, the mic for every app and bringing an app to the front come
//! next; until then they say so, as on other computers.

#[cfg(windows)]
pub use windows_laptop::WindowsLaptop;

#[cfg(windows)]
mod windows_laptop {
    use deck_core::laptop::{Laptop, NotYet};
    use deck_system::laptop as win;

    pub struct WindowsLaptop;

    impl Laptop for WindowsLaptop {
        fn play_sound(&self, file: &str) -> Result<(), String> {
            NotYet.play_sound(file)
        }

        fn media(&self, key: &str) -> Result<(), String> {
            win::media(key)
        }

        fn hotkey(&self, keys: &str) -> Result<(), String> {
            win::hotkey(keys)
        }

        fn open_app(&self, path: &str) -> Result<(), String> {
            win::open_app(path)
        }

        fn open_website(&self, url: &str) -> Result<(), String> {
            win::open_website(url)
        }

        fn type_text(&self, text: &str) -> Result<(), String> {
            win::type_text(text)
        }

        fn lock(&self) -> Result<(), String> {
            win::lock()
        }

        fn mic_everywhere(&self, change: &str) -> Result<Option<bool>, String> {
            NotYet.mic_everywhere(change)
        }

        fn focus_app(&self, targets: &[&str]) -> Result<bool, String> {
            NotYet.focus_app(targets)
        }

        fn front_app(&self) -> String {
            NotYet.front_app()
        }

        fn running_apps(&self) -> Vec<String> {
            NotYet.running_apps()
        }
    }
}
