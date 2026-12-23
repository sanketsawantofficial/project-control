//! Test branch only: what the store copy says of itself, and its start-with-Windows switch.
fn main() {
    #[cfg(windows)]
    {
        use deck_system::startup::*;
        let mut said = format!("from the store: {}, started by Windows: {}, starts with Windows: {}\n", from_store(), started_by_windows(), starts_with_windows("KreZ Control"));
        said += &format!("on: {:?}, now {}\n", set_start_with_windows("KreZ Control", true), starts_with_windows("KreZ Control"));
        said += &format!("off: {:?}, now {}\n", set_start_with_windows("KreZ Control", false), starts_with_windows("KreZ Control"));
        std::fs::write(std::env::args().nth(1).unwrap(), said).unwrap();
    }
}
