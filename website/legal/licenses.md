# Open-source licences

*Last updated: {{UPDATED}}*

{{APP_NAME}} is built with these open-source parts. Thank you to everyone who makes them. Each is used under its licence; the full licence texts are on each project's site.

## The Windows app

| Part | Licence | What it does |
| --- | --- | --- |
| Python (embeddable package) | PSF License | Runs the app; its licence file ships in the download |
| aiohttp | Apache-2.0 | The web server, the live link and the OBS client |
| qrcode | BSD | The pairing QR code |
| pywebview | BSD-3-Clause | The app's own window, on Microsoft WebView2 (part of Windows) |
| pythonnet, clr_loader | MIT | pywebview's bridge to WebView2 |
| proxy_tools, bottle | MIT | Small helpers pywebview needs |
| cffi | MIT | Under clr_loader |
| pycparser | BSD-3-Clause | Under cffi |
| typing_extensions | PSF License | Under pywebview |
| comtypes | MIT | Windows audio |
| pycaw | MIT | Per-app volume and the level meter |
| Inno Setup | Inno Setup License | Builds the installer; its setup program ships inside Setup.exe |

## The Android app

| Part | Licence | What it does |
| --- | --- | --- |
| zxing-android-embedded | Apache-2.0 | Scanning the laptop's QR code |
| ZXing core | Apache-2.0 | Reading the QR code |
| AndroidX Core and its small helpers | Apache-2.0 | Asking for the camera |

## Look

Icons are drawn in the style of Lucide (ISC licence). The app and this website use your device's own fonts.

## Not part of the app

OBS Studio is a separate program by the OBS Project, under its own licence (GPL-2.0). {{APP_NAME}} only talks to it through its built-in remote control, and includes none of its code.
