fn main() {
    slint_build::compile("ui/app.slint").expect("the window's .slint file compiles");
    // The KreZ mark (plan 4.12) as the exe's icon: Explorer, the taskbar and the tray
    // (tray.rs loads resource 1). Only for Windows builds; a missing resource compiler
    // leaves the exe without an icon rather than failing the build.
    println!("cargo:rerun-if-changed=app.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon_with_id("app.ico", "1");
        if let Err(e) = res.compile() {
            println!("cargo:warning=the app icon was not built into the exe: {e}");
        }
    }
}
