//! The product's name, version and data folder live in one place until the switch to
//! the new apps (docs/rebuild.md): project_control/__init__.py. Read them at build time.

use std::fs;
use std::path::Path;

fn main() {
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../project_control/__init__.py");
    println!("cargo:rerun-if-changed={}", home.display());
    let text = fs::read_to_string(&home).expect("project_control/__init__.py names the product");
    println!("cargo:rustc-env=DECK_APP_NAME={}", value(&text, "APP_NAME"));
    println!(
        "cargo:rustc-env=DECK_VERSION={}",
        value(&text, "__version__")
    );
    println!(
        "cargo:rustc-env=DECK_DATA_FOLDER={}",
        value(&text, "DATA_FOLDER")
    );
    let constants =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../project_control/constants.py");
    println!("cargo:rerun-if-changed={}", constants.display());
    let constants =
        fs::read_to_string(&constants).expect("project_control/constants.py names the website");
    println!(
        "cargo:rustc-env=DECK_WEBSITE={}",
        value(&constants, "WEBSITE")
    );
}

/// The text between the quotes on the line `NAME = "…"`.
fn value(text: &str, name: &str) -> String {
    text.lines()
        .find_map(|line| {
            let rest = line
                .strip_prefix(name)?
                .trim_start()
                .strip_prefix('=')?
                .trim();
            Some(rest.trim_matches('"').to_string())
        })
        .unwrap_or_else(|| panic!("{name} is missing from project_control/__init__.py"))
}
