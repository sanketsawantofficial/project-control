# What's left: the designs against the apps

Checked on 4 December 2026 (version 0.41.0), updated for 0.42.0: every screen of the final designs ([modules.md](modules.md), modules 42 to 82, and [design/build-guide.md](design/build-guide.md)) against the PC app, the phone app and the website as they are. Also checked: features the first Python app had that the apps don't have yet.

**Built** means it works now. **Missing** is what the design asks for that isn't there yet. Rows are in the order to build them: the fixes first, then the safety screens, then the streaming screens, then the rest.

## The audit of 4 December 2026 (0.51.0)

Every board of the design canvas (18 PC, 19 phone, the tablet, 4 website) was read again and each of its words looked for in the PC app, the phone app and the website. Where the board shows something the apps don't do, it is listed below under **Missing**, and the module is counted as part built until it does. Sample names on the boards (Riya, Skyline Racer, the chat lines) don't count.

This changed eight modules from done to part built: 46, 49, 55, 60, 61, 62, 65 and 68. The count was **18 done, 23 part built, 4 not started: about 66%** (it was 73%, counted against a shorter list).

### The plan: what gets built, in this order

| Batch | Modules | What |
| --- | --- | --- |
| 1 (done, 0.51.0) | 73, 70, 62, 69 | Settings › Look (done). **After the stream**: the marks of each stream as YouTube chapters with Copy, rename a mark, clips (with Show), what Mic Guard caught, kept 7 days on this PC; Home's Last stream card opens it. Quit asks first (Keep running or Quit). Show for a clip came in 0.54.0 |
| 2 | 76, 72, 60 | **Routines**: When (a time, an app opens or comes to the front, going live, the stream ends, a phone connects, only its key) and Then (steps that each wait for OBS); Try it now; Recent runs say where a run stopped and why; Panic stops a routine; a routine that isn't for streaming waits while live. The palette gets Routines and a Recent group; a key shows a routine's step |
| 3 (done, 0.53.0 and 0.54.0) | 77, 69 | **Mini deck**: six keys floating on top, Ctrl+Alt+K, remembers where it was; the **mic light**: a dot that turns red with the word Muted, never takes the focus. Tray: Clip saved alert with Show |
| 4 (done, 0.54.0, 0.55.0 and 0.63.0) | 53, 55, 49 | **Android extras**: Quick Settings tiles (Panic as a hold, Clip, Mute everywhere, Focus, Desk sign), a home screen widget, a live notification while live; each says Not connected instead of guessing. Effects: keep the screen on while live, dim when idle, battery and charging. Look: rename and unpair this phone, buzz when I tap, lock to upright |
| 5 (done, 0.56.0) | 44, 66 | Sounds: groups, Play both or Stop the first, quieter music while a sound plays, a short wait against double taps; on the PC: trim, fade in and out, Pads or List, shown or hidden on phones |
| 6 (done, 0.57.0) | 67, 62, 61 | Phones: Clock and Helper jobs, Identify, effects per phone, each phone's battery and how fast it answers; Home: the desk mic's level; first run: the Try it step (your first real tap) |
| 7 (done, 0.58.0) | 57, 50, 51, 47 | Work: snippets with fill-ins (today's date), window keys (snap, other screen, next desktop), push to talk, hold to leave a call; the desk sign follows the focus timer and calls; call keys and snippets beside the tablet's keys; Mic Guard's call version |
| 8a (done, 0.59.0) | 65, 68, 46 | Templates: only decks without OBS, Start empty, name the deck; Settings: start with Windows, the update check (off until you turn it on), check recording space, how long What happened keeps; Panic: pick what to hide, hold to end the stream |
| 8b (done, 0.60.0) | 74, 73 | Effects: reduce motion, scene pictures on keys, hardware acceleration (stays off: decisions); Look: contrast, Your own accent with the guard that darkens it, use on phones too |
| 8c (done, 0.61.0) | 71, 75 | Your own pictures on keys; app keys with the program's icon; the list of apps and games, Open then switch scene, Bring to front, put on the bar, Try it now |
| 9 (done, 0.62.0) | 52, 60, 43, 76 | Show plans made on the PC, with cues; keys with a BRB timer, clips saved, OBS's processor use, the next part; mark the moment from chat; a routine's step on its key; Recent runs kept |
| 10 (done, 0.63.0) | 79, 81, 82, and the last bits of 53, 55, 70, 72, 77, 78 | Website: Try it here (a pretend deck in the browser), the questions, today's phone pictures; help pages: Did this help (sends nothing unless pressed); privacy: what goes where as a table. Then the home screen widget, Effects switches on the phone, Make it a key and Next time, snippets in Ctrl+K, the mini deck's gaps and See-through, and the OBS panel checked at 220 px in a browser (inside OBS is yours to check) |

## 1. Fix first: the website says things the apps can't do yet

Done in 0.42.0: `share-decks.md`, `make-it-yours.md`, `settings.md`, `decks.md`, `edit-deck.md` and `coming-soon.md` now say what the apps do today, and mark the rest "coming soon". The home page's "Backups and Find a key" is true again.

## 2. The first Python app had these; the apps don't yet

| Feature | Today |
| --- | --- |
| Key colours and icons on the phone | Done (0.42.0) |
| The phone's bottom bar (Mic, pinned keys, Undo, Panic) | Done (0.42.0); pins chosen in the PC editor and on each phone (0.47.0) |
| Decks that switch by themselves (an app in front, going live, working hours) | Done (0.42.0) |
| Save and add decks from a file (share decks) | Done (0.42.0) |
| Backups with Restore | Done (0.42.0) |
| Find a key in the editor | Done (0.42.0) |
| Keys with steps and folders in the PC editor | Done (0.42.0) |
| Favourites (keys you use most) | Done (0.64.0): counted on this PC only; the Deck page may ask to put them first; Settings › Privacy turns the counting off or forgets it |
| Update check (opt-in) | Done (0.59.0): Settings › Starting and updates |
| Themes (Graphite and others) on the phone and PC | PC: Settings › Look (0.51.0); phones take the accent and contrast (0.60.0) |
| Scene pictures on scene keys | PC: Settings › Effects (0.60.0); phones: Preview |
| Phone jobs: one phone for chat, one for keys | Done (0.50.0) |

## 3. Safety screens (Max steps)

| Module | Built | Missing |
| --- | --- | --- |
| 46 Panic | One tap hides; Undo; Ctrl+Alt+P, tray and the panel inside OBS; the phone's sheet where each item ticks when OBS confirms it; Bring back one item; Didn't work with Try again; Undo all; Ask first as a setting (off); pick what to hide (mic, camera, BRB, all sound) and Hold to end the stream (0.59.0) | — (measuring under 300 ms on your laptop: try-the-app) |
| 47 Mic Guard alert | Red warning, buzz, I meant it; works with OBS closed (Windows); Unmute that waits for OBS, with Didn't work; Pause for 10 minutes; the call version (in your call, Unmute in Teams or Zoom, with Mute everywhere); the silent mic's two checks, Check again and I'm quiet on purpose; Your voice right now (0.58.0) | — |
| 48 Before you go live | Problems with one-tap fixes; passing checks folded away; Fix the safe ones (all at once); the Off, 3, 5 or 10 s countdown with Cancel; On air only once OBS says so; the Windows pop-ups reminder; OBS missing state | — (the PC's Home: Fix the safe ones and Count down first, 0.46.0) |

## 4. Phone screens

| Module | Built | Missing |
| --- | --- | --- |
| 42 Pair this phone | QR code; pick your PC and check six digits; wrong PC and no PC found; Skip for now shows an example deck (0.46.0) | — |
| 43 Chat | Twitch, YouTube and Kick with YT, TW and KK tags; plain text; Questions, Paid and Mentions with counts; hold to pin or hide, with Undo; Quiet; pins clear after the stream; hold a line to Mark the moment (0.62.0) | — |
| 44 Sounds | Play from the phone; Now playing with Stop all; Starting… then Playing once OBS confirms; empty state; Test mode (only you hear sounds); groups as buttons, Play both or stop the first, quieter music while a sound plays, a double tap plays once (0.56.0) | — |
| 45 Preview | Studio Mode keys on the deck; the Preview page: a picture about every 2 s while open; Preview first, a scene into Preview, Next, On air; the transition from OBS's list; keys say Switching…, Hiding…, Showing… while they wait, Didn't work after 2 s | — |
| 49 Look | Key sizes; tally light; Language; the bottom bar; key colours and icons; pages in your order, shown or hidden; text size 100 to 200%; rename and unpair this phone from the phone, Buzz when I tap, Lock to upright, hide the phone's own bars (0.54.0) | — |
| 50 Tablet | Keys fill wider screens; 5 columns from 600 wide, 6 from 900 with Chat or Work (focus ring, desk sign) beside; call keys and Snippets in Work (0.58.0) | — |
| 51 Tally and desk sign | On air, REC, Ready (Studio Mode's preview), Off air, OBS closed and NO LINK, full screen, for one scene; the desk sign (In a meeting, Focus, Free, Back soon), chosen on the phone | — (a key and the focus timer set the desk sign, 0.58.0; buttons that hide after 3 s, 0.46.0) |
| 52 Show plan and timers | Parts with names, minutes and a scene, kept on the phone; a countdown with a buzz at 1 minute and at zero, then Over by … in red; Next puts the next part's scene on air; a reminder every 15, 30 or 60 minutes; Break to BRB and I'm back; the plan kept on the PC, made in Settings › Show plan or on a phone (0.62.0) | — |
| 53 Android extras | Quick Settings tiles (Panic opens the app's question, Save clip, Mute everywhere, Focus, Desk sign), each Not connected without the PC; a notification while live (On air, the mic as OBS says, Mute, Save clip, Stop; Mic Guard's words; Not connected when the link is lost) that keeps the link with the app closed, for at most 10 minutes without the PC, and shows on the lock screen (0.55.0) | — (a home screen widget: what the PC confirmed, Save clip, Mute everywhere and Open, Not connected without the PC, 0.63.0) |
| 54 Phone on its side | Keys 5 across (two rows on a phone) at Large and Medium; the bar becomes a rail on the right with Panic at the bottom corner | — |
| 55 Effects | Look › Effects: Auto, Full, Light; keys dip a little when pressed (Full); Auto picks Light on a phone Android calls low on memory or that gives apps 128 MB or less; the phone's own "remove animations" always wins; Keep the screen on (while connected, while live, or the phone's setting), dim after a minute without a tap, a low battery warning while live and not charging (0.54.0) | — (Look › This phone: Hold pop-ups while live, Scene pictures on Preview, Live levels in Mic Guard's warning, 0.63.0) |
| 56 First time on the phone | Three cards (Your keys, The bar, Panic) over the bottom of the deck; Skip always there; keys stay usable; shown once per phone | — |
| 57 Work deck | Work keys run from the deck; the focus ring (25 or 50 minutes) with a quiet Done? once per block: a 5-minute break, another block, or finish | — (the desk sign follows the focus timer, 0.58.0; snippets fill in the date, window keys, push to talk) |
| 58 Editing with dials | Levels: drag a dial in Fine (1), Normal (5) or Fast (10) steps with a light tick per step; set when let go, shown once OBS confirms; − and + use the same step; Shift, one tap above the keys (0.50.0) | — |
| 59 Small phones | At 360 × 640: 2 Large, 3 Medium or 4 Small keys across; keys never under 96 dp (Large, Medium) or 56 dp (Small, List); the top buttons and Look's rows scroll sideways; Look and Levels at most 300 dp tall, scrolling | Check on your Asus (the pictures drawn here at 360 × 640, in `docs/design/phone/`, show 2, 3 and 4 keys across, the bar and Mic Guard's answers in view; Small keys cut long words with …, 0.63.0) |
| 60 Keys with live numbers | Number keys: time live, dropped frames, sending speed, from OBS's stream status; OBS's processor use and clips saved this stream (0.52.0); dashes until OBS sends them; Break with a timer and Show plan: next part, counting on the key; a routine key's step (0.62.0) | — |

## 5. PC screens

| Module | Built | Missing |
| --- | --- | --- |
| 61 First run | The board's four steps (0.57.0): Connect OBS Studio (Find it for me, Do it by hand instead, I don't use OBS, Panic's scene), Pair your phone (the QR code right there), Pick a starting deck, Try it (your first real tap, as this PC answered it) with Next, if you like; Skip setup for now | — |
| 62 Home | The Last stream card: scenes as a bar with their times, marks, clips and catches, counts; the desk mic's level; each phone's battery and how fast it answers (0.57.0) | — |
| 63 Deck | Keys lit by OBS; click runs one; Find a key (Ctrl+F); Live now and Work now on top (0.49.0) | — |
| 64 Key editor | Name, colour, action, fields, move, remove; pages and decks; Find an action; steps and folders; Try this key; Long press and Two taps (0.48.0); On Shift (0.50.0) | — |
| 65 New deck from a template | Six templates with a preview of their keys (0.49.0); save decks to a file and add them back (Settings); Only decks that work without OBS, Start empty, Name your deck (0.59.0) | — |
| 66 Sounds | Add, rename, volume, who hears (On stream, Only you); groups, trim (starts at, plays for), fade in and out, Pads or List, shown or hidden on phones (0.56.0) | — |
| 67 Phones | List, rename, remove asks first, QR code, six digits; a job per phone: Deck, Chat, Tally light, Desk sign (0.50.0), Clock, Helper; Identify; effects per phone; each phone's Android and app version, network, battery (warns under 20%) and how fast it answers (0.57.0) | — |
| 68 Settings | Profile, Chat, OBS, Panic, Mic Guard, the check, Security, Decks in files and backups, Effects, Shortcuts (0.47.0), Privacy, remove and reset; Start with Windows, the update check (off until you turn it on), recording space in the check, how long What happened keeps (0.59.0) | — |
| 69 Tray and alerts | Open, Panic, Undo, Quit; Ctrl+Alt+P and Ctrl+Alt+U; silent pop-ups for Mic Guard, a lost phone and OBS while the window is closed, with Settings › Alerts by the clock (0.49.0); closing the window asks Keep running or Quit, with Remember my choice and Settings › Closing the window (0.51.0); Clip saved alert, a click shows the file (0.53.0); Mini deck and Mic light in the tray menu (0.54.0) | — |
| 70 After the stream | Marks while live as YouTube chapters (rename, Copy chapters, the rules said on screen); clips once OBS saved them; what Mic Guard caught; 7 days on this PC; Home's link (0.51.0); Show for a clip (0.54.0) | — (Make it a key: scenes put on air twice or more, clips, marks, when the deck has no key for them; Next time: a note the check before going live shows, 0.63.0) |
| 71 Icons and images | Built-in icons, picked in the PC editor (0.47.0), in groups (0.50.0). **Your own picture…** (PNG or JPEG, made key-sized and kept by the app); app keys take the program's own icon; phones get each picture once (0.61.0) | — |
| 72 Command palette | Ctrl+K inside the window: pages, Panic, Undo, Go live, decks, keys, scenes, sounds (0.46.0); routines and a Recent group (0.52.0) | — (snippets copy with their fill-ins, apps and work keys by kind, 0.63.0) |
| 73 Your own theme | Settings › Look: Midnight, Graphite, Deep sea; Violet, Blue, Orchid; the contrast guard (0.51.0); key colours (0.47.0); Contrast (Soft, Normal, High), Your own accent that the guard darkens, Use on phones too (0.60.0) | — |
| 74 Performance and effects | Settings › Effects: Auto, Full, Light; Auto follows Windows' animations and the PC's memory (0.46.0); effects per phone (0.57.0); Reduce motion, Scene pictures on keys, Hardware acceleration shown as Off (0.60.0) | — |
| 75 Add an app or game | App keys in the library; **Browse…** picks a program, file, folder or sound, and a new key takes the program's name (0.49.0). The Start menu's apps and games as a list; **Open it** (brings it to the front if it's open), **Open it, then switch scene** (waits for its window, Panic stops the wait), **Bring it to the front** (never starts it); put on the bar and Try this key from the editor | — (its icon is counted with 71) |
| 76 Routines | When (a time, a program opens or comes to the front, going live, the stream ends, a phone connects, only by hand) and Then (a key's steps, each waiting for OBS); Try it now; Recent runs say where a run stopped and why; Panic stops a routine; not for streaming waits while live; the palette runs one; a key runs one (PC only) (0.52.0); a routine key shows its step, Recent runs kept after a restart (0.62.0) | — |
| 77 Mini deck and mic light | The mic light: Muted, Mic on or No OBS, always or only while muted, in a corner of the main screen, never takes the focus, clicks go through (0.53.0). The mini deck: six keys of the deck in use on top, Ctrl+Alt+K, drag to move, opens where it was left (and back on the main screen if that screen is gone), a click never takes the focus (0.54.0) | — (clicks go through the gaps between its keys, See-through, 0.63.0) |
| 78 Panel inside OBS | Panic, Undo, OBS and the mic; the scene with On air while live; Mic Guard's warning; the Panic hotkey | Check it at 220 px inside OBS itself (step 62 of try-the-app.md). In a browser at 220 px, with a long scene name and Mic Guard's warning, nothing is cut off and both buttons are 56 px (0.63.0) |

## 6. Website

| Module | Built | Missing |
| --- | --- | --- |
| 79 Home | Midnight, features, For work, downloads | — (Try it here, more questions, today's phone pictures drawn from the app's own code, 0.63.0) |
| 80 Download | Windows and Android buttons, what's new, QR code; SmartScreen help under the buttons; each file's SHA-256 with how to check it (0.46.0) | — |
| 81 Help pages | A topic list, numbered steps; search across every page (the box above the list) | — (Did this help: sends the page's name and Yes or No only when pressed, 0.63.0) |
| 82 Privacy | What goes where | — (What goes where as a table; Only with a yes for chat, the update check and Did this help; no crash reports, 0.63.0) |

## 7. Checks the design asks for

- Done (0.64.0): the phone's keys measured at 360 × 640, 390 × 844, 430 × 932, 844 × 390 and 1180 × 820, each key size, with 200% text and in Hindi (`EverySizeTest`); the PC's Deck page pictured at 960 × 600, 1280 × 800 and 1920 × 1080 (`docs/design/pc/`).
- Done (0.64.0): a contrast test of the PC's and the phone's colours (`tests/test_contrast.py`, and every look and accent in `pc/app/tests/looks.rs`). It found three faint colours; all three are fixed.
- Yours: the measurements on the laptop and the Asus: CPU and memory while streaming, tap to OBS, Panic to hidden (`spikes/RESULTS.md`).
- Yours: the Hindi words checked by a Hindi speaker.

## The count

- 45 design screens (38 to 82): 43 done (the base, 38 to 41, and 39 screens), 2 part built, both waiting only for a check on your hardware: 59 (small phones, on your Asus) and 78 (the panel inside OBS at 220 px). None not started. About 98% (a part-built screen counts half). Counted row by row after batch 10 (0.63.0); after batch 9 it was 35 done, 89%.
- 12 features from the first Python app: all 12 back (favourites in 0.64.0).
