use std::{fs, path::Path};

fn main() {
    // Debug builds carry the element names the walk-through tests find buttons by (plan
    // 8.11); the release build the owner downloads stays without them
    let debug = std::env::var("PROFILE").as_deref() == Ok("debug");
    let config = slint_build::CompilerConfiguration::new().with_debug_info(debug);
    slint_build::compile_with_config("ui/app.slint", config)
        .expect("the window's .slint file compiles");
    gallery();
    // The KreZ mark (plan 4.12) as the exe's icon: Explorer, the taskbar and the tray
    // (tray.rs loads resource 1), with the product's name and version from product.toml
    // in Properties › Details and Task Manager, never the crate's working name. Only for
    // Windows builds; a missing resource compiler leaves the exe without them rather
    // than failing the build.
    println!("cargo:rerun-if-changed=app.ico");
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../product.toml");
    println!("cargo:rerun-if-changed={}", home.display());
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let text = fs::read_to_string(&home).expect("product.toml names the product");
    let (name, version) = (value(&text, "APP_NAME"), value(&text, "VERSION"));
    let mut res = winresource::WindowsResource::new();
    res.set_icon_with_id("app.ico", "1")
        .set("ProductName", &name)
        .set("FileDescription", &name)
        .set("ProductVersion", &version)
        .set("FileVersion", &version)
        .set("OriginalFilename", "deck-app.exe")
        .set_version_info(winresource::VersionInfo::PRODUCTVERSION, packed(&version))
        .set_version_info(winresource::VersionInfo::FILEVERSION, packed(&version));
    if let Err(e) = res.compile() {
        println!("cargo:warning=the app icon was not built into the exe: {e}");
    }
}

/// The ready decks (plan 9.3): every deck file in `gallery/`, built into the app, so a new
/// one is a new file and no code. src/gallery.rs reads the list this writes.
fn gallery() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("gallery");
    println!("cargo:rerun-if-changed={}", folder.display());
    let mut files: Vec<_> = fs::read_dir(&folder)
        .expect("the gallery folder is there")
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    files.sort();
    let mut list = String::from("pub static FILES: &[(&str, &str)] = &[\n");
    for path in files {
        let id = path
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("a plain file name");
        list.push_str(&format!(
            "    ({id:?}, include_str!({:?})),\n",
            path.display().to_string()
        ));
    }
    list.push_str("];\n");
    let out = Path::new(&std::env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("gallery.rs");
    fs::write(out, list).expect("the gallery list is written");
}

/// The text between the quotes on the line `NAME = "…"` (as pc/core/build.rs reads it).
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

/// A version as Windows' four 16-bit words: major, minor, patch, then the test version's
/// place (alpha 1 to 99, beta 101 to 199, rc 201 to 299) or 1000 for a release, so
/// 1.0.0-beta.1 is 1.0.0.101 and 1.0.0 is 1.0.0.1000 (as scripts/semver.mjs does).
fn packed(version: &str) -> u64 {
    let (core, test) = version.split_once('-').unwrap_or((version, ""));
    let mut parts = core.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
    let mut word = || parts.next().unwrap_or(0) & 0xFFFF;
    let (major, minor, patch) = (word(), word(), word());
    let place = match test.split_once('.') {
        Some((stage, step)) => {
            let step = step.parse::<u64>().unwrap_or(0).min(99);
            match stage {
                "alpha" => step,
                "beta" => 100 + step,
                _ => 200 + step,
            }
        }
        None => 1000,
    };
    (major << 48) | (minor << 32) | (patch << 16) | place
}
