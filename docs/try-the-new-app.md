# Trying the new PC app

The new PC app (Rust, step 3 of the rebuild) installs **beside** the current app: its own folder, its own Start menu entry with "(new app)" after the name. Your current app and its decks are not touched. Close the current app first, so the two don't both talk to OBS and your phone at once.

## Get it

1. Open the download website's GitHub release "Latest test build".
2. Download the file ending in `-setup-<version>.exe`.
3. Run it. Windows may warn that the app isn't known yet (no paid signature in the free beta): **More info, Run anyway**.

## Try it (about 20 minutes)

1. **First start:** it offers to bring your current decks over. Choose **Bring them over**. Your current app's file is only read.
2. **Welcome:** choose **Pair a phone** later; first check **Home** says OBS is connected (open OBS if not).
3. **Deck:** your keys should look as on the phone. Click a scene key: OBS should switch, and the key should say **On air**.
4. **Panic:** press **Ctrl+Alt+P** while another app is in front. OBS should cut to your safe scene and mute the mic. Then **Undo** on Home.
5. **Laptop keys:** try one music key (play/pause), one shortcut key, one app key.
6. **Tray:** close the window. The app's icon should stay by the clock; right-click it: **Open**, **Panic**, **Quit**.
7. **Panel inside OBS:** Settings, OBS, **Copy** the panel's address. In OBS: **Docks, Custom Browser Docks**, paste it, name it. The dock should show Panic and the mic.
8. **Settings, Mic Guard:** say something. The bar should pass the line.

## The new phone app (0.38.0 and newer)

1. From the same release, download `-android-<version>.apk` on your phone (or use the download page) and install it. From 0.40.0 it installs over the old Android app.
2. On the PC: **Phones, Add a phone**. On the phone: **Scan the QR code**, allow the camera.
3. The phone shows your deck. Tap a scene key: OBS switches, and the key says **On air** or **Showing**.
4. Tap **Panic**: the safe scene and the mic muted; **Undo** appears.
5. Close the phone app and open it again: it reaches the PC by itself, no scan.
6. **Sounds** on the PC: your current sounds should be there. Play one from the phone's **Sounds** chip.
7. Mute the mic in OBS and talk: the phone shows a red warning and buzzes; **I meant it** clears it.
8. Press a key that starts the stream with the mic muted: the phone shows the check with **Unmute**, and **Go live anyway**.

## Tell me

For each step: worked, or what you saw instead (a photo of the screen is best). Also: how much CPU the app uses in Task Manager while streaming. The new phone app pairs only with the new PC app; the current Android app stays with the current PC app.
