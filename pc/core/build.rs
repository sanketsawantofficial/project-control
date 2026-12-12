//! The product's name, version, data folder and website live in one place: product.toml
//! at the top of the repository. Read them at build time.

use std::fs;
use std::path::Path;

fn main() {
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../product.toml");
    println!("cargo:rerun-if-changed={}", home.display());
    let text = fs::read_to_string(&home).expect("product.toml names the product");
    println!("cargo:rustc-env=DECK_APP_NAME={}", value(&text, "APP_NAME"));
    println!("cargo:rustc-env=DECK_VERSION={}", value(&text, "VERSION"));
    println!(
        "cargo:rustc-env=DECK_DATA_FOLDER={}",
        value(&text, "DATA_FOLDER")
    );
    println!("cargo:rustc-env=DECK_WEBSITE={}", value(&text, "WEBSITE"));
    println!(
        "cargo:rustc-env=DECK_PUBLISHER={}",
        value(&text, "PUBLISHER")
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
        .unwrap_or_else(|| panic!("{name} is missing from product.toml"))
}
