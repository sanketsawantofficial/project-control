//! The PC itself on Windows, from `deck-system`: shortcuts, media keys, typing, programs,
//! websites, locking, bringing an app to the front, sounds, the mic for every app.

#[cfg(windows)]
pub use windows_laptop::WindowsLaptop;

#[cfg(windows)]
mod windows_laptop {
    use deck_core::laptop::{Laptop, PcLoad};
    use deck_system::laptop as win;

    pub struct WindowsLaptop;

    impl Laptop for WindowsLaptop {
        fn play_sound(&self, file: &str) -> Result<(), String> {
            win::play_sound(file)
        }

        fn stop_sound(&self) {
            win::stop_sound();
        }

        fn media(&self, key: &str) -> Result<(), String> {
            win::media(key)
        }

        fn hotkey(&self, keys: &str) -> Result<(), String> {
            win::hotkey(keys)
        }

        fn hotkey_in_app(&self, keys: &str) -> Result<(), String> {
            win::hotkey_in_app(keys)
        }

        fn keys_down(&self, keys: &str) -> Result<(), String> {
            win::keys_down(keys)
        }

        fn keys_up(&self, keys: &str) -> Result<(), String> {
            win::keys_up(keys)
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

        fn power(&self, what: &str) -> Result<(), String> {
            win::power(what)
        }

        fn pictures_folder(&self) -> Option<std::path::PathBuf> {
            win::pictures_folder()
        }

        fn voicemeeter(&self, channel: &str, change: &str) -> Result<f32, String> {
            deck_system::voicemeeter::change(channel, change)
        }

        fn voicemeeter_look(&self) -> Option<Result<String, String>> {
            deck_system::voicemeeter::look()
        }

        fn app_volume(&self, program: &str, change: &str) -> Result<Option<(u8, bool)>, String> {
            deck_system::volume::app_volume(program, change)
        }

        fn windows_volume(&self, change: &str) -> Result<Option<(u8, bool)>, String> {
            deck_system::volume::windows_volume(change)
        }

        fn mic_everywhere(&self, change: &str) -> Result<Option<bool>, String> {
            deck_system::mic::microphone(change)
        }

        fn focus_app(&self, targets: &[&str]) -> Result<bool, String> {
            deck_system::apps::focus(targets)
        }

        fn front_app(&self) -> String {
            deck_system::apps::front_program()
        }

        fn running_apps(&self) -> Vec<String> {
            deck_system::apps::open_programs()
        }

        fn mic_meter(&self) -> Option<(f64, bool)> {
            Some((deck_system::mic::level()?, deck_system::mic::muted()?))
        }

        fn on_battery(&self) -> bool {
            deck_system::effects::on_battery()
        }

        fn twenty_four_hours(&self) -> Option<bool> {
            deck_system::clock::twenty_four_hours()
        }

        fn mic_muted(&self) -> Option<bool> {
            deck_system::mic::muted()
        }

        fn pc_load(&self) -> Option<PcLoad> {
            let load = deck_system::load::now();
            Some(PcLoad {
                processor: load.cpu,
                graphics: load.gpu,
                memory: (load.memory_total_mb > 0.0)
                    .then(|| load.memory_used_mb * 100.0 / load.memory_total_mb),
            })
        }

        fn own_usage(&self) -> Option<(u64, u64, u32)> {
            deck_system::usage::own()
        }

        fn copy_text(&self, text: &str) -> Result<(), String> {
            win::copy_text(text)
        }

        fn show_file(&self, path: &str) -> Result<(), String> {
            win::show_file(path)
        }

        fn starts_with_windows(&self) -> bool {
            deck_system::startup::starts_with_windows(deck_core::APP_NAME)
        }

        fn network_is_public(&self) -> Option<bool> {
            deck_system::startup::network_is_public()
        }

        fn now_playing(&self) -> Option<(String, String)> {
            deck_system::media::now_playing()
        }

        fn set_start_with_windows(&self, on: bool) -> Result<(), String> {
            deck_system::startup::set_start_with_windows(deck_core::APP_NAME, on)
        }

        fn fetch_text(&self, url: &str) -> Option<String> {
            deck_system::startup::fetch_text(url)
        }

        fn fetch_calendar(&self, url: &str) -> Option<String> {
            deck_system::startup::fetch_calendar(url)
        }

        fn installed_apps(&self) -> Vec<deck_core::laptop::InstalledApp> {
            deck_core::laptop::apps_in(&win::start_menu_folders())
        }

        fn program_of_shortcut(&self, path: &str) -> Option<String> {
            win::program_of_shortcut(path)
        }

        fn program_icon(&self, path: &str) -> Option<(u32, u32, Vec<u8>)> {
            win::program_icon(path)
        }
    }
}
