# Decks for every job

A **deck** is a set of pages of keys for one job: streaming, meetings, work, presenting. Make as many as you like and switch between them in one tap. Your phone always shows the one in use.

![Your decks on the phone](../img/decks.jpg)

## Pick what you'll use it for

The first time the laptop app opens, it asks **What will you use it for?** Pick one or more, press **Set up**, and each becomes a ready deck. Every key can be changed later. Skipped it? Add decks any time: **Deck › + Add a deck**. Moving from another laptop? Bring your own decks with a file: [Share your decks](share-decks.html).

![What will you use it for?](../img/app-chooser.jpg)

| Deck | What's on it |
| --- | --- |
| **Streaming** | Your own OBS scenes and camera, built from OBS when it's open, with **Clip** pinned to the bottom bar beside Mic. Needs OBS. |
| **Meetings** | A page each for Teams, Zoom and Google Meet: mute, camera, raise hand, share, chat, leave. |
| **Work** | Copy, paste, cut, undo, redo, save, find; tabs, windows, screenshots, clipboard history, lock; Slack's handy keys. |
| **Everyday** | Music and volume keys, tabs, desktop, screenshot, lock. |
| **Presenting** | Start, next, previous, black screen and end, for PowerPoint and Google Slides. |
| **Gaming** | Discord mute and deafen, **Clip**, **Cam** (your camera in OBS, when OBS is open), music, switch app. No bottom bar: the keys get the whole screen. |
| **Editing** | A page each for DaVinci Resolve, Premiere Pro, CapCut, Photoshop and Audacity: play, split, blade or razor, ripple delete, markers, snapping, zoom to fit, undo and redo, save, export, record, with each app's own default shortcuts. More are in **What it does** when you change a key. |

## Switch decks

- **On the phone:** tap the deck's name at the top right, then the deck you want.
- **On the laptop:** **Deck**, then click the deck's name. **Rename** and **Remove** are next to it.

Every phone switches together, because the laptop keeps which deck is in use. **Panic** is the same on every deck: safety doesn't change with the job.

## Decks that switch by themselves

A deck can come onto your phone by itself: Meetings when Teams or Zoom comes to the front of the laptop, Presenting when PowerPoint does, Work during your working hours, Streaming while you're live.

1. In the laptop app, **Deck**, pick the deck, then **Switch by itself…** under its name.
2. Tick the programs that should bring it up. Programs open now are listed; type another one's name if it isn't ("zoom.exe").
3. Tick **During working hours** and pick the days and times (like weekdays, 09:00 to 17:30): the deck comes up when they start, and the deck you had comes back when they end. Times past midnight work too (22:00 to 02:00).
4. Tick **And while I'm live** for your streaming deck: it comes up when the stream starts, and the deck you had comes back when it ends.
5. **Save**. The line under the deck's name says what brings it up.

Being live wins: working hours never take the phone away while you stream. It reacts when the program in front *changes*, so a deck you pick yourself stays until something new comes to the front. Each time, the phone says why ("Meetings deck: Zoom is in front").

Only the file name of the program in front is read (like `zoom.exe`): never a window's title or anything on your screen, and it never leaves your laptop. Works on Windows. Browser tabs (Google Meet, Slides) can't bring a deck up by themselves, since that would mean reading the tab's title.

## How app keys work

A key for Teams, Zoom, Meet, PowerPoint or Slack brings that app to the front, then presses the app's own shortcut, as if you had pressed it on the keyboard.

**Why don't Discord, Teams or Zoom keys light up?** Those apps don't tell other programs whether you're muted, so the key can't know. It never guesses: an OBS key lights up because OBS confirms it; these keys only say they pressed the shortcut. Want one key that remembers which way it goes? Make it a **two-way key** (Mute, then Unmute).

- **The app must be open.** If it isn't, the phone says so ("Teams isn't open") and nothing is pressed.
- **Google Meet** works in Chrome, Edge, Firefox, Brave, Opera and Vivaldi, in the tab whose title has "Meet" in it.
- **Work** and **Everyday** keys press into whatever window you're using, like the keyboard does.
- **Leave** needs a long press, like **End stream**: one slip never ends a call.
- The keys are each app's standard shortcuts. If you changed a shortcut inside the app, change the key too, or use **Press a shortcut** to set your own.
- **Discord** keys don't bring Discord to the front, so your game keeps focus. If Discord doesn't react while you play, add the same keys in Discord: **Settings › Keybinds**.

The app presses keys only when you tap one. It never watches your keyboard, and nothing you type or see leaves your laptop.

## Without OBS

A deck with no OBS keys (Meetings, Work…) doesn't need OBS at all: the phone says **Connected** instead of "OBS is closed", and the **Mic**, **Undo** and **Panic** bar appears only when OBS is open.

![The Work deck without OBS](../img/work.jpg)
