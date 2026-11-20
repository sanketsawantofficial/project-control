Test build for the owner. Not signed yet, so Windows and Android will warn before installing.

## Windows laptop

1. Download the `-windows-` zip and unzip it (right-click › Extract All).
2. Open the folder and double-click **Start**. If Windows says it protected your PC: **More info › Run anyway**.
3. Setup opens in your browser. Press **Show QR code** and scan it with the phone.
4. No OBS at hand? Double-click **Try it without OBS**.

In OBS: Tools › WebSocket Server Settings › tick **Enable WebSocket server**.

## Android phone

1. Download the `.apk` on the phone and open it. Allow installing from your browser when Android asks.
2. Open the app and type the address Setup shows on the laptop, like `192.168.1.23:8765`.

The same page also works without the app: scan the QR code with the phone's camera.

## Inside OBS (no plugin needed)

Setup shows a link for a panel with Panic, Undo and Mic Guard. In OBS: **Docks › Custom Browser Docks…**, paste the link, press **Apply**.

Full steps and what to report: `docs/try-the-app.md`.
