# The KreZ mark (plan 4.16)

The owner's own logo (11 Dec 2026, "use this logo"): a slanted K and Z of white bars, the Z's top bar and the K's leg in an amber-to-red-orange sweep, and the Z's bottom bar fading from white into orange. `owner-logo.webp` is the owner's picture; the mark is redrawn from it as clean vector paths on its grid (768 by 512), on a black tile (`#0C0C0E`). It replaced the pixel KZ of plan 4.12.

- `mark.svg`: the mark on its rounded tile (the website's `logo.svg`, every PNG and the PC `.ico`).
- `mark-square.svg`: full bleed, the glyph inside the 66-unit safe circle (the maskable web icon).
- `scripts/logo.mjs` holds the four layers (the bar, the white bars, the top bar, the leg) and writes both SVGs, `site/public/logo.svg` and the Android vectors. The PC window (`pc/app/ui/parts.slint`, `Mark`) and the phone (`ui/Mark.kt`) draw the same paths.

When the mark changes: run `node scripts/logo.mjs`, then render the PNGs from the SVGs with the pre-installed Chromium and rebuild the `.ico` (ImageMagick: `convert 16.png 24.png 32.png 48.png 64.png 128.png 256.png pc/app/app.ico`). The files rendered:

| File | Size |
| --- | --- |
| `pc/app/app.ico` | 16, 24, 32, 48, 64, 128, 256 (the exe, Explorer, taskbar, tray, installer) |
| `pc/app/ui/images/app.png` | 256 (the window's own icon) |
| `site/public/icon-192.png`, `icon-512.png` | the web app icons |
| `site/public/icon-maskable-512.png` | from `mark-square.svg` |
| `phone/androidApp/src/main/res/mipmap-*/ic_launcher.png` | 48 to 192, for Android 6 and 7 |

Android 8 and newer use the adaptive icon (`mipmap-anydpi-v26/ic_launcher.xml`): the black background, the vector foreground with its gradients and a white monochrome layer for themed icons, both in `drawable-v26/` (vector gradients need Android 7 or newer; Android 6 and 7 use the PNGs).
