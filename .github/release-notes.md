Test build for the owner. Not signed yet, so Windows and Android will warn before installing.

## Windows laptop (Windows 10 or 11, 64-bit)

1. Download the `-setup-` file and open it. If Windows says it protected your PC: **More info › Run anyway**. No admin password needed.
2. Click through the installer. It adds the app to the Start menu (and the desktop if you tick it).
3. The app opens in its own window. Go to **Phones**, press **Show QR code** and scan it with the phone.
4. If Windows Firewall asks, press **Allow**.
5. No OBS at hand? Start menu › **try without OBS**.

To remove it: Windows Settings › Apps › Installed apps. Your deck and paired phones stay, in case you reinstall.

Rather not install? The `-windows-` zip is the same app: unzip it and double-click **Start**.

In OBS: Tools › WebSocket Server Settings › tick **Enable WebSocket server**.

## Android phone

1. Download the `.apk` on the phone and open it. Allow installing from your browser when Android asks.
2. Open the app and type the address the laptop app shows under **Phones**, like `192.168.1.23:8765`.

The same page also works without the app: scan the QR code with the phone's camera.

## Inside OBS (no plugin needed)

In the laptop app, **In OBS › Copy** gives a link for a panel with Panic, Undo and Mic Guard. In OBS: **Docks › Custom Browser Docks…**, paste it, press **Apply**.

Full steps and what to report: `docs/try-the-app.md`.
