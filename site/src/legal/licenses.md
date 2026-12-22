# Open-source licences

*Last updated: {{UPDATED}}*

{{APP_NAME}} is built from these open-source parts. Thank you to everyone who makes them. Each is used under its licence; the full texts are on each project's site.

<h2 id="slint">Made with Slint</h2>

<p><a href="https://slint.dev" rel="noopener"><img class="slint-badge" src="img/made-with-slint.png" alt="Made with Slint" width="212" height="97"></a></p>

The Windows app's window is drawn with [Slint](https://slint.dev), used under the Slint Royalty-free Licence 2.0. That licence asks for this badge on the page the app is downloaded from, so it sits here and, small, at the bottom of the download page.

## The Windows app

| Part | Licence | What it does |
| --- | --- | --- |
| Slint | Slint Royalty-free 2.0 | The window |
| Rust's standard library | MIT or Apache-2.0 | The language the app is written in |
| tokio, tokio-tungstenite, futures-util | MIT, or MIT or Apache-2.0 | Talking to OBS Studio and the phones without busy waiting |
| rustls, tokio-rustls (with ring) | Apache-2.0, ISC or MIT | The encrypted link to the phones |
| rcgen | MIT or Apache-2.0 | The PC's own certificate, made on first start |
| hmac, sha2, base64, getrandom | MIT or Apache-2.0 | Signing and checking every message |
| serde_json | MIT or Apache-2.0 | Reading OBS's messages |
| qrcodegen | MIT | The QR code a phone pairs with |
| mdns-sd | Apache-2.0 or MIT | Finding the PC on your home network |
| if-addrs | MIT or BSD-3-Clause | This PC's address, for the QR code |
| chrono | MIT or Apache-2.0 | Local time |
| image | MIT or Apache-2.0 | Your own key pictures |
| rfd | MIT | Windows' own file picker |
| windows | MIT or Apache-2.0 | Windows' own calls: audio, keys, the tray |
| IBM Plex Sans and Mono | SIL Open Font License 1.1 | The fonts of the PC app, the phone app and this website; the licence ships beside them |
| Host Grotesk | SIL Open Font License 1.1 | The headings of this website; the licence ships beside it |
| Inno Setup | Inno Setup License | Builds the installer; its setup program ships inside Setup.exe |

Under these sit a few hundred smaller Rust parts, each MIT, Apache-2.0, BSD, Zlib, ISC, BSL-1.0, Unicode-3.0 or CC0.

## The Android app

| Part | Licence | What it does |
| --- | --- | --- |
| Kotlin and Compose Multiplatform | Apache-2.0 | The language and the screens |
| AndroidX Activity and Core | Apache-2.0 | Showing the screens on Android |
| OkHttp, Okio | Apache-2.0 | The encrypted link to the PC |
| kotlinx.serialization | Apache-2.0 | Reading the link's messages |
| zxing-android-embedded, ZXing core | Apache-2.0 | Scanning the PC's QR code |

## This website

Built with Astro, marked and qrcode (MIT) and TypeScript (Apache-2.0). None of them run in your browser: the pages are made ahead of time.

## Look

Icons are drawn in the style of Lucide (ISC licence).

## Not part of the app

OBS Studio is a separate program by the OBS Project, under its own licence (GPL-2.0). {{APP_NAME}} only talks to it through its built-in remote control, and includes none of its code.
