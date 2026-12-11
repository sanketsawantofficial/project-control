# The KreZ mark (plan 4.12)

A bold, geometric K whose upper arm sweeps like the top of a Z, white (`#F4F4F8`) on black (`#0B0B0E`), drawn from scratch on a 64-unit grid. The owner's sample (a watermarked stock logo) set the style only; nothing was traced or copied from it.

- `mark.svg`: the mark on its rounded tile (the website's `logo.svg`, every PNG and the PC `.ico`).
- `mark-square.svg`: full bleed, the glyph inside the 66-unit safe circle (the maskable web icon).
- `scripts/logo.mjs` holds the three paths and writes both SVGs, `site/public/logo.svg` and the Android vectors. The PC window (`pc/app/ui/parts.slint`, `Mark`) and the phone (`ui/Mark.kt`) draw the same paths.

When the mark changes: run `node scripts/logo.mjs`, then render the PNGs from the SVGs with the pre-installed Chromium and rebuild the `.ico` (ImageMagick: `convert 16.png 24.png 32.png 48.png 64.png 128.png 256.png pc/app/app.ico`). The files rendered:

| File | Size |
| --- | --- |
| `pc/app/app.ico` | 16, 24, 32, 48, 64, 128, 256 (the exe, Explorer, taskbar, tray, installer) |
| `pc/app/ui/images/app.png` | 256 (the window's own icon) |
| `site/public/icon-192.png`, `icon-512.png` | the web app icons |
| `site/public/icon-maskable-512.png` | from `mark-square.svg` |
| `phone/androidApp/src/main/res/mipmap-*/ic_launcher.png` | 48 to 192, for Android 6 and 7 |

Android 8 and newer use the adaptive icon (`mipmap-anydpi-v26/ic_launcher.xml`): the black background, the vector foreground and a monochrome layer for themed icons.
