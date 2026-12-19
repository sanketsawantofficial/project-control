# The KreZ mark (plan 4.35)

The owner's choice (18 Dec 2026, "Open corner", then "Key"): a deck key, like the keys on the deck, whose white outline opens at the bottom right where the owner's KZ sits, with a shaded face and an orange status light in its top-right corner, on a black tile (`#0C0C0E`). The KZ is the owner's own logo (plan 4.16, `owner-logo.webp`): a slanted K and Z of white bars, the Z's top bar and the K's leg in an amber-to-red-orange sweep, and the Z's bottom bar fading from white into orange, redrawn as clean vector paths.

Everything is drawn on a 512 board, as filled shapes only (no strokes), so SVG, Slint, Compose and Android vectors draw it the same. Two versions: **big**, and **small** for 40 px and under (a thicker outline, a bigger KZ, no light), so the key still reads in a taskbar, a tray or a browser tab.

- `mark.svg`: the big mark on its rounded tile (every PNG from 48 px up).
- `mark-small.svg`: the small mark on its rounded tile (the `.ico` at 16, 24 and 32 px; the website's `logo.svg`, shown at 24 and 32 px and as the tab icon).
- `mark-square.svg`: full bleed, the key inside the 40 % safe circle (the maskable web icon).
- `scripts/logo.mjs` holds the shapes and writes the three SVGs, `site/public/logo.svg`, the Android vectors (phone and watch, with a one-colour layer for themed icons), the PC window's `Mark` (between the `logo.mjs` markers in `pc/app/ui/parts.slint`) and the phone's `ui/Mark.kt`. `tests/logo.test.mjs` fails when any of them is out of date.

When the mark changes: run `node scripts/logo.mjs`, then render the PNGs from the SVGs with any SVG renderer (the pre-installed Chromium, or resvg) and rebuild the `.ico` (ImageMagick: `convert 16.png 24.png 32.png 48.png 64.png 128.png 256.png pc/app/app.ico`, 16 to 32 from `mark-small.svg`). The files rendered:

| File | Size |
| --- | --- |
| `pc/app/app.ico` | 16, 24, 32 (small), 48, 64, 128, 256 (the exe, Explorer, taskbar, tray, installer) |
| `pc/app/ui/images/app.png` | 256 (the window's own icon) |
| `site/public/icon-192.png`, `icon-512.png` | the web app's install icons (PWA) and the Apple touch icon |
| `site/public/icon-maskable-512.png` | from `mark-square.svg` |
| `phone/androidApp/src/main/res/mipmap-*/ic_launcher.png` | 48 to 192, for Android 6 and 7 |

Android 8 and newer use the adaptive icon (`mipmap-anydpi-v26/ic_launcher.xml`): the black background, the vector foreground with its gradients (the key at 62 % of the 108 units, so the KZ stays inside the 66 safe circle) and a white one-colour layer for themed icons, both in `drawable-v26/` (vector gradients need Android 7 or newer; Android 6 and 7 use the PNGs).
