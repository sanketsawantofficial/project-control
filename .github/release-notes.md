Test build for the owner. Not signed yet, so Windows and Android will warn before installing.

## Windows PC (Windows 10 or 11, 64-bit)

1. Download the `-setup-` file and open it. If Windows says it protected your PC: **More info › Run anyway**.
2. Click through the installer. It removes the first Python app if it's there, then the app starts and offers to bring its decks over.
3. In OBS: Tools › WebSocket Server Settings › tick **Enable WebSocket server**.
4. In the app: **Phones › Add a phone** shows a QR code.

## Android phone (Android 6 and newer)

1. Download the `-android-` `.apk` on the phone and open it. Allow installing from your browser when Android asks. It installs over the old Android app.
2. Open it and scan the PC's QR code, or pick your PC and check the six digits.

## Inside OBS (no plugin needed)

In the app: **Settings › OBS › Copy** the panel's address. In OBS: **Docks › Custom Browser Docks…**, paste it, press **Apply**.

Full steps and what to report: `docs/try-the-app.md`.
