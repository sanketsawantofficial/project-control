# Legal checklist

A checklist to review with a lawyer and a chartered accountant before the first sale. Facts last checked in November 2026. Not legal advice.

| Area | What we do | When |
| --- | --- | --- |
| Name and trademark | No "OBS" and no Elgato "Stream Deck" in our name or icon, and we don't call our own product a stream deck. Search IP India, USPTO and EUIPO, then get a lawyer's view; file classes 9 and 42. The working name is "KreZ Control", not yet searched: see [brand.md](brand.md#name) | Proper search before any money is spent on the name; file before launch |
| Open-source licences | No GPL or LGPL package in the laptop app, phone page or Android app until the open-source decision is made. Every package gets a row in the table below. Every build lists third-party licences. An OBS plugin, if we ever build one, is GPL with public source in its own repository | From stage 1 |
| Policies | Privacy, terms, 14-day refunds, security (security.txt), copyright. A one-page privacy policy must be online before the Android app is listed, because it uses the camera to scan the QR code | Done 22 Nov 2026 (0.17.0): privacy policy, terms of use and licences pages on the website; security.txt once CONTACT_EMAIL is set on Netlify. Still to do: the owner sets CONTACT_EMAIL; a lawyer reads them; refunds wording before the first sale |
| Privacy law | Build to India's DPDP Rules now (most duties apply from mid-May 2027); GDPR basics for EU buyers; under-18s need a parent's consent, so the free app needs no account and Pro checkout asks buyers to confirm they are 18 or have a parent's permission | From stage 2 |
| Data | Never collect audio, video, chat, keystrokes or files; the payment provider holds the buyer's email and we hold none; crash reports opt-in | Always |
| Sounds | Users' own sounds stay on their PC; we never bundle meme sounds; our starter pack is original (paid ElevenLabs plan) or CC0, with a log of how each sound was made | Stage 4 |
| Payments and tax | A merchant of record sells and handles VAT/GST; prices shown include tax; an accountant for income tax and for GST on payouts from abroad | Stage 6 |
| Microsoft Store | Listing says "needs OBS Studio" in its first lines; privacy policy link; age rating | Stage 3 |
| Google Play | Free app with no purchases or payment links inside; data safety form; identity verification; a demo mode so reviewers can try it without a laptop; ask for local-network access on Android 17 and newer | Stage 3 |
| Other platforms | Twitch Developer Agreement, YouTube API terms and its shared daily quota, Discord only through the user's shortcuts | As each lands |

## Third-party licences

The first app's Python packages left with it on 3 December 2026 (Git history keeps their rows). Inno Setup (its own licence, which allows commercial use) builds Setup.exe; its installer program ships inside Setup.exe, the app does not use it.

The repo's own checks and scripts (`npm test` at the top, `scripts/*.mjs`) use Node's built-in test runner and modules only: no packages, nothing shipped.

Fonts and icons: IBM Plex and Host Grotesk (SIL Open Font License), Lucide (ISC). Keep their notices.

The apps ([rebuild.md](rebuild.md)); a test fails if one of their packages has no row here:

| Package | App | Licence | Used for |
| --- | --- | --- | --- |
| slint | PC | GPL-3.0-only, or Slint Royalty-free 2.0, or Slint Software 3.0: we take Royalty-free 2.0 | The window. Met by section 2(b): Slint's official badge (`site/public/img/made-with-slint.png`, unchanged) in the download page's footer and on the licences page; the app has no AboutSlint (5 December 2026) |
| winit (through Slint's `unstable-winit-030` feature, no new package) | PC | Apache-2.0 | Already inside Slint; the feature lets the mic light and the mini deck open without taking the focus |
| slint-build | PC, build only | As slint | Turns the `.slint` files into Rust |
| winresource | PC, build only, Windows | MIT | Builds the app icon (`pc/app/app.ico`, our own mark) into `deck-app.exe` (plan 4.12). Brings toml and version_check, already in Cargo.lock: only winresource is new |
| hmac | PC | MIT OR Apache-2.0 | The sign-in signature |
| sha2 | PC | MIT OR Apache-2.0 | SHA-256, under hmac |
| base64 | PC | MIT OR Apache-2.0 | Secrets and signatures as text |
| getrandom | PC | MIT OR Apache-2.0 | Random secrets from Windows |
| serde_json | PC | MIT OR Apache-2.0 | OBS's messages, and the worked examples in tests |
| tokio | PC | MIT | Waiting on the network without busy loops |
| tokio-tungstenite | PC | MIT | The WebSocket to OBS, and the stand-in OBS |
| VoicemeeterRemote64.dll (VB-Audio) | PC, not shipped | Free to use in any project since March 2021 (VB-Audio) | Loaded from VoiceMeeter's own folder on the PC when a VoiceMeeter key is pressed; never bundled |
| futures-util | PC | MIT OR Apache-2.0 | Under the WebSocket |
| rustls | PC | Apache-2.0 OR ISC OR MIT | TLS for the phone link (with ring's crypto: Apache-2.0 AND ISC) |
| tokio-rustls | PC | MIT OR Apache-2.0 | TLS on the network sockets |
| rcgen | PC | MIT OR Apache-2.0 | The PC's own certificate, made on first start |
| ring | PC | Apache-2.0 AND ISC | Already in the app through rustls; used directly to lock saved deck files and app logs with a password (PBKDF2, AES-256-GCM; plans 6.74, 6.75) |
| i-slint-backend-testing | PC (tests only) | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 | Part of Slint, used under the same Royalty-free licence as Slint itself; only in the walk-through tests (plan 8.11), never built into the app |
| i-slint-core | PC | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 | Part of Slint and already inside it, used under the same Royalty-free licence 2.0 as `slint` itself; asked for one thing, whether anything in the window has the keyboard. Brings nothing new |
| if-addrs | PC | MIT OR BSD-3-Clause | This PC's addresses on the home network, for the QR code |
| chrono | PC | MIT OR Apache-2.0 | Local time, for the greeting, "What happened" and a snippet's {date}, {time} and {day} |
| qrcodegen | PC | MIT | The QR code a phone pairs with |
| rfd | PC | MIT | Windows' own file picker, for adding a sound (Windows only; brings windows-sys, raw-window-handle: MIT or Apache-2.0) |
| windows | PC | MIT or Apache-2.0 | Windows' own calls (shortcuts, later the tray and the mic), Windows only |
| mdns-sd | PC | Apache-2.0 OR MIT | Announces the PC on the home network (`_ctrldeck._tcp`), for pairing without the camera |
| image | PC app | MIT OR Apache-2.0 | Makes your own key pictures and programs' icons key-sized (PNG and JPEG only). Already in the app through Slint; brings png, zune-jpeg, zune-core, moxcms, byteorder-lite, bytemuck, num-traits (each MIT, Apache-2.0, BSD-3-Clause, Zlib or Unlicense, at our choice): no new package in Cargo.lock |
| flate2 | PC app | MIT OR Apache-2.0 | Unpacks an Elgato profile file (a zip) when you add one as a deck (flow review 41). Already in the app through png; brings miniz_oxide, crc32fast, adler2, simd-adler32 (each MIT, Apache-2.0 or Zlib, at our choice): no new package in Cargo.lock |
| png | PC, pictures only | MIT OR Apache-2.0 | Saves the window's pictures (`examples/shots.rs`); never in the app |
| IBM Plex Sans and Mono (fonts) | PC, phone, website | SIL Open Font License 1.1 | The one typeface (plan 4.19): 5 weights cut down to Latin, with `OFL.txt` beside them in `pc/app/ui/fonts/`; the same files in `phone/androidApp/src/main/res/font/` (licence in `assets/fonts/OFL.txt`) and `site/public/fonts/` (with `OFL.txt`) |
| Host Grotesk (font) | Website | SIL Open Font License 1.1 | The website's headings and big numbers (plan 3.12): one file with every weight, cut down to Latin, in `site/public/fonts/`, its copyright line in the same `OFL.txt`; no reserved font name |
| org.jetbrains.compose.runtime:runtime | Phone | Apache-2.0 | Compose |
| org.jetbrains.compose.foundation:foundation | Phone | Apache-2.0 | Layout and text |
| org.jetbrains.compose.ui:ui | Phone | Apache-2.0 | Drawing and touch |
| androidx.activity:activity-compose | Phone | Apache-2.0 | Shows Compose in the Android app |
| androidx.fragment:fragment | Phone | Apache-2.0 | 1.8.5, already under Google Play services' Wearable library at an older version; named so the QR scanner's activity result gets a Fragment that handles it (Android Lint) |
| androidx.core:core | Phone | Apache-2.0 | 1.18.0, already under activity-compose. Hides the phone's bars for Look › Hide the phone's bars; named on its own so its version is fixed |
| org.jetbrains.compose.ui:ui-test | Phone, tests only | Apache-2.0 | Same version as Compose. Lays out the screens at every size in the jvm tests (`EverySizeTest`). Never in the Android app |
| org.jetbrains.skiko:skiko-awt-runtime-linux-x64 | Phone, tests only | Apache-2.0 | 0.150.2. Skia's Linux library, so `scripts/phone_shots.py` can draw the app's own screens for the website. Never in the Android app |
| com.journeyapps:zxing-android-embedded | Phone | Apache-2.0 | Scanning the PC's QR code (4.3.0, without its newer zxing core) |
| com.google.zxing:core | Phone | Apache-2.0 | Reading the QR code (3.3.0, the last that runs on Android 6) |
| com.squareup.okhttp3:okhttp | Phone | Apache-2.0 | The encrypted WebSocket to the PC, its certificate pinned (4.12.0) |
| com.squareup.okio:okio (through OkHttp) | Phone | Apache-2.0 | OkHttp's input and output |
| com.google.android.gms:play-services-wearable | Phone and watch | Android Software Development Kit License (Google's, free, not open source) | The watch deck's link between the phone app and its own watch app (19.0.0). Brings play-services-base, -basement and -tasks under the same licence. No GPL or LGPL; it carries messages only between this app and its watch app, never to the internet. Phones without Google Play services simply have no watch link |
| org.jetbrains.kotlinx:kotlinx-serialization-json | Phone | Apache-2.0 | The link's messages (R4), and reading the worked examples in tests |
| astro | Website, build only | MIT | Builds the pages |
| @astrojs/check | Website, build only | MIT | Checks the TypeScript |
| marked | Website, build only | MIT | Turns the docs and legal pages from Markdown into HTML |
| qrcode | Website, build only | MIT | The QR code to the Android app, drawn when the site is built (brings pngjs, yargs, dijkstrajs: MIT or ISC) |
| typescript | Website, build only | Apache-2.0 | Checks the TypeScript |

What they bring with them was checked too (27 November 2026):

- **The PC app:** 383 Rust crates in the Windows build (checked again on 28 November 2026 with the Phones screen). ring, under rustls, is Apache-2.0 AND ISC; none carries the old OpenSSL licence. All are MIT, Apache-2.0, BSD, Zlib, ISC, BSL-1.0, Unicode-3.0 or CC0, except Slint's own crates, which are licensed as slint.
- **The Android app:** only AndroidX, JetBrains (Compose, Kotlin) and Guava's small `listenablefuture` libraries, all Apache-2.0, and since 16 December 2026 Google Play services' Wearable library for the watch deck (see its row).
- **The watch app (Wear OS):** the same libraries as the Android app, no others.
- **The website's build:** MIT, ISC, BSD, Apache-2.0, BlueOak, CC0 and MPL-2.0 packages. One exception: Astro's optional image tool, sharp, brings libvips (LGPL-3.0). It runs only while the site builds; nothing of it is in the published pages, and no image goes through it yet.
- **The tools:** Rust's standard library (MIT OR Apache-2.0), Kotlin's (Apache-2.0), Gradle and the Android Gradle plugin (Apache-2.0) build the apps.

Not allowed without a decision first:

| Package | Licence | What we do instead |
| --- | --- | --- |
| obsws-python | GPL-3.0-only | Our own small OBS client on aiohttp |
| pynput | LGPL-3.0 | Direct Windows calls that only send keys |
| pystray | LGPL-3.0 | Our own small tray wrapper |
| zeroconf | LGPL-2.1 | A small network announcer of our own |
