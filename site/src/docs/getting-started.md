# Getting started

You need a Windows 10 or 11 laptop and an Android phone on the same Wi-Fi. For streaming, OBS Studio 30 or newer.

## 1. Install on your laptop

1. Download the Windows installer from the [home page](../index.html#download).
2. Open it and click through. No admin password is needed.
3. Windows may say it protected your PC: this early build isn't signed yet. Choose **More info**, then **Run anyway**.
4. If Windows Firewall asks, press **Allow**. That is how your phone reaches the laptop.

## 2. Turn on OBS's remote control (for streaming)

Only if you stream with OBS. Once, in OBS: **Tools › WebSocket Server Settings**, tick **Enable WebSocket server**, press **OK**. {{APP_NAME}} reads the password by itself; you never type it.

## 3. Open the app

Start **{{APP_NAME}}** from the Start menu. The first time, four short steps, each saying what it found:

1. **Your decks:** had the first {{APP_NAME}} app? **Bring them over** (its file is only read) or **Start fresh**.
2. **OBS Studio:** whether the app found OBS. OBS is optional: **I don't use OBS** sets it up for work keys only, and **Settings › OBS Studio** changes it later.
3. **Panic:** where it is (Home, your phone, Ctrl+Alt+P in any app), and the scene it cuts to, picked from OBS's own list.
4. **Your phone:** **Pair a phone**, or **Later**. Your phone shows a few lines on how the deck works, once.

Its window then opens on **Home**: whether you're live, the scene on air, and big **Panic** and **Undo** buttons.

![Home in the laptop app](../img/app-home.jpg)

The app opens in a window of its own, with its own icon on the taskbar. Close it and it asks: **Keep running** (your phone, Mic Guard and the Panic shortcut keep working, and the window opens again from the tray or the Start menu) or **Quit**. Tick **Remember my choice** and it stops asking; change it under **Settings › Closing the window**.

To stop everything, press **Quit** at the foot of the sidebar, or **Settings › Quit now**. Your stream carries on: OBS doesn't need this app.

## Find anything: Ctrl+K

With the window in front, press **Ctrl+K** and type a few letters: a key, a scene, a routine, a sound, a deck or a page. **Enter** runs the highlighted line; the arrow keys move it; **Esc** closes. Panic and Undo are there too. With nothing typed, Panic comes first, then your last three picks, marked **Recent** (kept until the app quits). With nothing typed, Enter does nothing, so a stray key press can't hide your stream.

Ctrl+K works only inside the window: the app still doesn't watch your keyboard anywhere else.

> Use **{{APP_NAME}}**, not **{{APP_NAME}} - try without OBS**. The second one is practice mode with a pretend OBS: keys light up, but your real OBS hears nothing. Practice mode always shows a yellow banner.

Next: [Connect your phone](connect-phone.html).
