# Getting started

You need a Windows 10 or 11 PC and an Android phone on the same Wi-Fi. For streaming, OBS Studio 30 or newer.

## 1. Install on your PC

1. Download the Windows installer from the [home page](../index.html#download).
2. Open it and click through. No admin password is needed.
3. Windows may say it protected your PC: this early build isn't signed yet. Choose **More info**, then **Run anyway**.
4. If Windows Firewall asks, press **Allow**. That is how your phone reaches the PC.

## 2. Turn on OBS's remote control (for streaming)

Only if you stream with OBS. Once, in OBS: **Tools › WebSocket Server Settings**, tick **Enable WebSocket server**, press **OK**. {{APP_NAME}} reads the password by itself; you never type it.

## 3. Open the app

Start **{{APP_NAME}}** from the Start menu. Had the first {{APP_NAME}} app? It first asks to **Bring them over** (its file is only read) or **Start fresh**. Then six short steps, each saying what it found:

1. **Welcome:** no account, Panic and Mic Guard always on, and everything changeable later. **I have a deck to bring in** opens a deck file: you see what's in it, and **Add decks** skips to the last step.
2. **What will you use it for?** Core and Safety (Panic, Mic Guard, the check) are always on. Pick any of Streaming, Sounds, Gaming, Work and meetings, Editing and Everyday; each pick brings its deck, the ones you leave out stay out of your way, and **Settings › Modules** changes this any time.
3. **Apps found on this PC:** the apps the app knows in your Start menu (OBS Studio, Teams, Zoom, Discord, DaVinci Resolve, Spotify and more), each with what it adds and a switch for what it goes with. Only the names in your Start menu are read, on this PC. With Streaming, **Connect OBS Studio:** press **Find it for me**: the app reads OBS's own settings file on this PC for the password, and says **Connected to OBS Studio** with how many scenes it sees. Not found? **Do it by hand** shows the three clicks in OBS. **OBS later** goes on without it. Once OBS is connected, pick the scene **Panic** cuts to.
4. **Add your phone:** the QR code is right there. No app on the phone yet? Point its camera at the same code: the page that opens has the app and the steps. Then open the app, tap **Scan the QR code** and point it at the code again; the step ticks once the phone is paired. **Pair later** skips it.
5. **Your look:** the look, the accent, key shape, spacing, text size and Reduce motion, with a preview. Panic stays red whatever you pick.
6. **Your decks are ready:** the first deck for your picks is made (Streaming: your OBS scenes, controls and a Mix page of bars; or Meetings, Work, Presenting, Editing, Gaming or Everyday), and you can pick another. Tap the key it names on your phone: the step says **It worked** only once this PC did it, or why it didn't. Then **Open my deck**.

**Skip setup for now** is always there. Your phone shows a few lines on how the deck works, once.

Its window then opens on **Home**: whether you're live, the scene on air, and big **Panic** and **Undo** buttons.

![Home in the PC app](../img/pc/home-live.jpg)

The app opens in a window of its own, with its own icon on the taskbar. Close it and it asks: **Keep running** (your phone, Mic Guard and the Panic shortcut keep working, and the window opens again from the tray or the Start menu) or **Quit**. Tick **Remember my choice** and it stops asking; change it under **Settings › Closing the window**.

To stop everything, press **Quit** at the foot of the sidebar, or **Settings › Quit now**. Your stream carries on: OBS doesn't need this app.

## Find anything: Ctrl+K

With the window in front, press **Ctrl+K** and type a few letters: a key, a scene, a routine, a sound, a deck, a page or a setting ("text size", "start with Windows"): a setting opens at its row. App keys show as **Open app**, and work and call keys are marked **Work**. A Type text key shows as **Copy snippet**: it goes on the clipboard with today's date filled in, ready for **Ctrl+V**, because typing it would land in the app's own window. **Enter** runs the highlighted line; the arrow keys move it; **Esc** closes. Panic and Undo are there too. With nothing typed, Panic comes first, then your last three picks, marked **Recent** (kept until the app quits). With nothing typed, Enter does nothing, so a stray key press can't hide your stream.

Ctrl+K works only inside the window: the app still doesn't watch your keyboard anywhere else.

> Use **{{APP_NAME}}**, not **{{APP_NAME}} - try without OBS**. The second one is practice mode with a pretend OBS: keys light up, but your real OBS hears nothing. Practice mode always shows a yellow banner.

Next: [Connect your phone](connect-phone.html).
