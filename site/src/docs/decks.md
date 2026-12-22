# Decks for every job

A **deck** is a set of pages of keys for one job: streaming, meetings, work, presenting. Make as many as you like. Your phone always shows the one in use.

![Your decks on the phone](../img/meetings.jpg)

## Your first deck

The first time the PC app opens, it offers to bring your decks over from the first {{APP_NAME}} app, if that was on this PC. Otherwise you start with one deck to fill. Moving from another PC? Bring your decks with a file: [Share your decks](share-decks.html).

**Edit deck › New deck** offers ready-made decks: **Streaming** (your OBS scenes; Controls with the mic, clip, record, going live and a mark; and a **Mix** page of bars for the mic, desktop audio, the PC's sound and the transition length, **Mute all** and a countdown), **Meetings** (a page each for Zoom, Teams and Meet, and a **Desk** page with Mute everywhere, **Notes** (the time on a new line in Home's Notes, ready to type after), a 25-minute focus timer, your light, the PC's sound and Lock), **Work** (Shortcuts, Windows, Apps and files, and **Snippets** with today's date and the time to start; add your own with Edit deck › This PC › **Type a text snippet**, and tick **Private** to keep its name off your phones), **Presenting**, **Editing** (DaVinci Resolve's Cut, Colour and Audio pages; Edit deck › Editing also has keys for Premiere Pro, CapCut, Vegas Pro and Filmora, each pressing that app's own default shortcut only while it's in front. Changed a shortcut in the editor? The key still presses the old one, so use **Press a shortcut** for it instead. A mode set to start with an editor brings its deck to your phones), **Gaming** (Game, with a **Game volume** bar for whichever program is in front, usually your game; Discord; and Clips), **Everyday** (Home with your lamp's level and warmth, a 10-minute timer and **Good night**, which turns off a Hue light, hides the windows and locks the PC; Music; Desk) and **Blank**. A light key uses the light set up in **Settings › Other apps**; with none set up, it says **Set up a light**. They show as cards in a grid, by group: each card has an icon, what the deck is for and its first keys (with **+N more**); click anywhere on a card to pick it. The name box and **Only decks that work without OBS** sit in one row above. Each shows the names on its keys before you pick it. Type a name in **Name your deck** first, or it takes the template's name. **Only decks that work without OBS** hides the ones that need OBS; **Start empty** makes a deck with one empty page. A scene key is made only for a scene OBS has, and a mic key only for the mic OBS names. Change anything after: each change saves itself.

## Switch decks

- **On the phone:** tap the deck's name in the row under the status line.
- **On the PC:** **Deck**, click the deck's name at the top, then **Use this deck**.

Every phone switches together, because the PC keeps which deck is in use. **Panic** is the same on every deck: safety doesn't change with the job.

## Your favourites first

After two weeks with a deck, and at least 30 presses on it, the **Deck** page may ask **Put your favourites first?** It names the keys you press most (each at least 5 times; scene keys, Panic, Undo and **Try this key** never count). **Move them** puts them at the front of the first page, on the PC and every phone: each swaps places with the key that was there, so no page gets more keys. **Not now** rests every suggestion for 14 days. It never asks while you're live, and it never moves a key by itself.

The counts are how many times each key was pressed and the day of the last press, in a file on this PC only. **Settings › Privacy › Suggest my favourites** turns the counting off; **Forget the counts** deletes the file.

## Decks that come up by themselves

A deck can come onto your phone by itself: Meetings when Teams or Zoom comes to the front of the PC, Work during your working hours, Streaming while you're live.

1. In the PC app, **Deck › Edit deck**, then the deck tab's **⋯** › **Comes up by itself…**. A panel opens on the right.
2. In it:
   - tick **When you go live** for your streaming deck: it comes up when the stream starts, and the deck you had comes back when it ends. One deck can be the live deck;
   - type a program that brings it up (`zoom.exe`) and press **Add** or Enter; **Remove** takes one off;
   - pick the days under **Working hours** (a tick shows the days that are on), type the start and end (`09:00`, `17:30`) and press **Set times**. The deck comes up when they start and the deck you had comes back when they end. Times past midnight work too (22:00 to 02:00).
3. It saves itself; press **Done** to close Edit deck.

Being live wins: working hours never take the phone away while you stream. The app reacts when the program in front *changes*, so a deck you pick yourself stays until something new happens. Each time, the PC app says why ("Meetings deck: Zoom is in front").

Only the file name of the program in front is read (like `zoom.exe`): never a window's title or anything on your screen, and it never leaves your PC. Works on Windows. Browser tabs (Google Meet, Slides) can't bring a deck up by themselves, since that would mean reading the tab's title.

## How app keys work

A key for Teams, Zoom, Meet, PowerPoint or Slack brings that app to the front, then presses the app's own shortcut, as if you had pressed it on the keyboard.

**Why don't Discord, Teams or Zoom keys light up?** Those apps don't tell other programs whether you're muted, so the key can't know. It never guesses: an OBS key lights up because OBS confirms it; these keys only say they pressed the shortcut.

- **The app must be open.** If it isn't, the phone says so ("Teams isn't open") and nothing is pressed.
- **Work** and **Everyday** keys press into whatever window you're using, like the keyboard does.
- The keys are each app's standard shortcuts. If you changed a shortcut inside the app, change the key too, or use **Press a shortcut** to set your own.

The app presses keys only when you tap one. It never watches your keyboard, and nothing you type or see leaves your PC.

## Keys that open an app or game

An app key does one of three things. Pick it under **What should the key do?**

- **Open it**: starts the app. If it's open already, it comes to the front instead, so you never get a second copy.
- **Open it, then switch scene**: the same, then it waits for the app's window (up to a minute) and puts the scene you picked on air. If the window doesn't come, or you press Panic, the scene stays as it is.
- **Bring it to the front**: only if it's open. It never starts the app.

The app finds the window by the program's file name (like `spotify.exe`), which Windows reads from the Start menu's shortcut when you pick the app. Some games start through a launcher that names no program: those keys can only **Open it**. Only this PC can make keys that open apps; a phone never can. We never close apps for you.

## Without OBS

A deck with no OBS keys (Meetings, Work…) doesn't need OBS at all. In **Settings › OBS Studio**, turn **Use OBS** off and the app never looks for it. See [Use it for work](work.html).

![The Work deck without OBS](../img/work.jpg)
