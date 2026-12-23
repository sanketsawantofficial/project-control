# Routines

A routine does a few steps by itself when something happens: you go live, a program opens, a time of day. Open **Routines** in the PC app's sidebar.

![Routines on the PC: your routines, the editor, and Recent runs](../img/pc/routines.jpg)

## Make one

1. Press **New routine** and give it a name.
2. **When**: pick what starts it.
   - **At a time of day**: type the time, like 09:00, and pick Every day, Weekdays or Weekends.
   - **Every so many minutes**: type how many, up to 720 (12 hours).
   - **A program opens**, **A program closes** or **A program comes to the front**: type its file name, like `zoom.exe` (as Task Manager shows it).
   - **I go live**, **The stream ends**, **Recording starts** or **Recording stops**.
   - **A scene goes on air**: pick the scene, like your break scene.
   - **A phone connects**.
   - **Only when I run it**: it never starts by itself.
3. **Then**: add the steps, the same ones a key can do. Each step waits for OBS to say it's done before the next one starts. A **Wait** step pauses for the seconds you type.
4. Press **Save**.

An empty Routines page offers eight ready ones, like **When the stream ends, stop recording** or a stretch reminder every hour. Pick one, then change it.

Tick **Not for streaming** for a routine that shouldn't run while you're live. If it's due while you're live, it waits and runs once the stream ends.

## Run, pause and stop

- **Try it now** runs a routine straight away. So does **Ctrl+K** in the PC app: type its name.
- A key can run one too: in the key editor pick **Work · Run a routine** and choose the routine. It's a key of its own, not one of several steps, and a routine can't start another routine. Like a key that opens a program, it's made on the PC only: the phone can press it but never make one. As it runs, the key shows **Step 2 of 4**; how it went shows on the key, not in Recent runs.
- The switch beside a routine turns it off and on. A key still runs a routine that's switched off.
- **Panic** stops a routine before its next step. Only one set of steps runs at a time: a routine that's due while a key's steps are running doesn't start, and Recent runs says so.

## Recent runs

**Recent runs** lists the last 20: what started each one, and how it went. A run that stopped says at which step and why, like "Step 2 of 3: OBS didn't answer in time". The list stays after the app quits, in its own file on this PC.

## Good to know

- Routines are made on the PC only, and stay on it: they're never in a deck file you share.
- To see which program is open or in front, the app reads its file name only, never a window title or anything on screen. It looks at the open programs only when a routine needs it, every 2 seconds.
- Starting the app never runs a routine by itself: if you're already live, or Zoom is already open, nothing happens until the next change.
