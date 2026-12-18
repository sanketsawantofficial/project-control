# PC app conventions

- OBS through obs-websocket v5 with our own small client (`pc/obs`); no OBS library. Test OBS code against the stand-in OBS in `pc/obs` (FakeObs); when the app needs a new OBS request, teach the stand-in the same request first.
- Put every Windows-only API (audio, media keys, tray, hotkeys) behind a small interface with a fake, so tests run on Linux (`pc/system`).
- Rust, `cargo fmt` and `cargo clippy -D warnings` clean; Slint with the software renderer; no `unsafe` outside the Windows parts, which sit behind interfaces with fakes as above.
