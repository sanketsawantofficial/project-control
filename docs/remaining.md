# What's left: the designs against the apps

Checked on 4 December 2026 (version 0.41.0): every screen of the final designs ([modules.md](modules.md), modules 42 to 82, and [design/build-guide.md](design/build-guide.md)) against the PC app, the phone app and the website as they are. Also checked: features the first Python app had that the apps don't have yet.

**Built** means it works now. **Missing** is what the design asks for that isn't there yet. Rows are in the order to build them: the fixes first, then the safety screens, then the streaming screens, then the rest.

## 1. Fix first: the website says things the apps can't do yet

The help pages were written for the first Python app. Some describe features the apps don't have yet, which breaks "Nothing pretends" ([rebuild.md](rebuild.md)).

| Page | Says, but not in the apps yet |
| --- | --- |
| `site/src/docs/share-decks.md` | Save decks to a file, add decks from a file |
| `site/src/docs/make-it-yours.md` | Themes, Panic side, text size, the bottom bar, key colours and icons on the phone |
| `site/src/docs/settings.md` | Backups and Restore, update check, themes |
| `site/src/docs/decks.md` | Decks that switch by themselves (apps, live, working hours), favourites |
| `site/src/docs/edit-deck.md` | Find a key, keys with steps, folders, Double tap |
| Home page (`index.astro`) | "Backups and Find a key" |

Fix: say plainly on each page what's there today, and mark the rest "Coming soon", until each feature comes back.

## 2. The first Python app had these; the apps don't yet

| Feature | Today |
| --- | --- |
| Key colours and icons on the phone | The PC keeps them; the phone shows names and states only |
| The phone's bottom bar (Mic, pinned keys, Undo, Panic) | Undo and Panic only; the PC keeps the pins but doesn't send them |
| Decks that switch by themselves (an app in front, going live, working hours) | Kept in the deck file, never acted on |
| Save and add decks from a file (share decks) | Missing |
| Backups with Restore | Missing (the deck file is saved safely, with no copies to go back to) |
| Find a key in the editor | Missing ("Find an action" is there) |
| Keys with steps and folders in the PC editor | They work, but can't be made or changed in the editor |
| Favourites (keys you use most) | Kept, never shown |
| Update check (opt-in) | Kept, never asked |
| Themes (Graphite and others) on the phone and PC | Midnight only |
| Scene pictures on scene keys | Missing (see Preview, module 45) |
| Phone jobs: one phone for chat, one for keys | Missing (module 67) |

## 3. Safety screens (Max steps)

| Module | Built | Missing |
| --- | --- | --- |
| 46 Panic | One tap hides; Undo; Ctrl+Alt+P, tray and the panel inside OBS | The sheet where each hidden item ticks when OBS confirms it; Bring back one item; the "one failed" state; Ask first as a setting; measuring under 300 ms on your laptop |
| 47 Mic Guard alert | Red warning, buzz, I meant it; works with OBS closed (Windows) | An Unmute button on the warning that waits for OBS; Didn't work path; Pause for 10 minutes; the silent mic's steps (Open mic settings in OBS); a call version |
| 48 Before you go live | Problems with one-tap fixes; Go live anyway | Passing checks folded away; Fix the safe ones (all at once); the 3, 5 or 10 s countdown with Cancel; the Windows pop-ups reminder; OBS missing state |

## 4. Phone screens

| Module | Built | Missing |
| --- | --- | --- |
| 42 Pair this phone | QR code; pick your PC and check six digits; wrong PC and no PC found | Skip for now |
| 43 Chat | Twitch, YouTube and Kick, each line names its site; plain text | Questions, Paid and Mentions chips with counts; pin a message on this phone; hold for a sheet with Undo; Quiet |
| 44 Sounds | Play from the phone; Stop the sound | Now playing with Stop all; Starting… until OBS confirms; groups; play two at once or stop the first; quieter music while a sound plays; short wait; Test mode banner; empty state |
| 45 Preview | Studio Mode keys on the deck | The Preview page: a picture every 2 s while open; Preview first with Next and Put … on air; transition choice; Hiding… and Showing… for sources |
| 49 Look | Key sizes; tally light; Language | Pages: order, show or hide, Main first; the bar editor (up to 5) with Panic side; text size 100 to 200% |
| 50 Tablet | Keys fill wider screens | 6 columns with chat beside; the Work layout |
| 51 Tally and desk sign | On air, full screen, for one scene | Ready (preview), REC, NO LINK states; the desk sign (In a meeting, Focus, Free, Back soon) |
| 52 Show plan and timers | — | All of it: parts with times, cues with a buzz, timers, Break to BRB and back, overtime warning |
| 53 Android extras | — | Quick Settings tiles, home screen widget, lock screen (Mute everywhere, Focus, Desk sign) |
| 54 Phone on its side | Turns with the phone | 5 × 2 keys with Panic on a rail, in the same place |
| 55 Effects and battery | — | Auto, Full, Light; Auto picks Light on weak phones |
| 56 First time on the phone | — | Three cards (keys, bar, Panic) with Skip |
| 57 Work deck | Work keys run from the deck | Focus ring; the "Done?" prompt once per block |
| 58 Editing with dials | — | Dials with Fine, Normal, Fast and a buzz per step; Shift layer |
| 59 Small phones | Keys never under 56 px at Small, 96 px at Medium | Check at 360 × 640 on your Asus; Levels in a sheet |
| 60 Keys with live numbers | — | Numbers (time live, dropped frames, sending speed) on keys, dashes until OBS sends them |

## 5. PC screens

| Module | Built | Missing |
| --- | --- | --- |
| 61 First run | Bring decks over; welcome with OBS's state, Pair a phone and Panic | Four steps, each saying what it checks; OBS optional on the first screen |
| 62 Home | Done | — |
| 63 Deck | Keys lit by OBS; click runs one | Find a key (Ctrl+F); Live now and Work now panels |
| 64 Key editor | Name, colour, action, fields, move, remove; pages and decks; Find an action | Tap, Hold, Double tap and Shift slots; steps and folders; a Try this key button (the engine has it, the window doesn't) |
| 65 New deck from a template | — | Template cards with a preview; import and export |
| 66 Sounds | Add, rename, volume, who hears (On stream, Only you) | Matches the design; check it on your laptop |
| 67 Phones | List, rename, remove asks first, QR code, six digits | Jobs per phone (Deck, Chat, Tally, Clock, Desk sign, Helper); Identify; effects per phone |
| 68 Settings | Profile, Chat, OBS, Panic, Mic Guard, the check, Security, Privacy, remove and reset | Speed and effects; the hotkeys listed |
| 69 Tray and alerts | Open, Panic, Quit; Ctrl+Alt+P | Mini deck and Mic light switches; which alerts show |
| 70 After the stream | — | Chapters from marks; copy for YouTube; clips; Make it a key |
| 71 Icons and images | Built-in icons | Icon groups; your own images; app keys with the program's own icon |
| 72 Command palette | — | Ctrl+K inside the window |
| 73 Your own theme | — | Presets (Midnight, Graphite…), key colours, the contrast guard |
| 74 Performance and effects | — | Auto, Full, Light |
| 75 Add an app or game | App keys in the library | Pick a program, its icon, put it on the bar, Try it now |
| 76 Routines | — | When and Then; Recent runs; Panic stops a routine |
| 77 Mini deck and mic light | — | Always-on-top mini deck; the mic light |
| 78 Panel inside OBS | Panic, Undo, OBS and the mic | Tally and scene; Mic Guard's warning; the hotkeys shown; check at 220 px wide |

## 6. Website

| Module | Built | Missing |
| --- | --- | --- |
| 79 Home | Midnight, features, For work, downloads | Phone pictures still show the first Android app; fix the claims in part 1 |
| 80 Download | Windows and Android buttons, what's new, QR code | Checksums; SmartScreen help on the download page itself |
| 81 Help pages | A topic list, numbered steps | Search; "Did this help" (sends nothing unless pressed); pages true to the apps (part 1) |
| 82 Privacy | What goes where | Matches; crash reports and update check stay "only with a yes" when they come |

## 7. Checks the design asks for, not done yet

- Screenshot tests at every size (360 × 640 to tablet; PC at 960 × 600, 1280 × 800, 1920 × 1080), each with 200% text and Hindi (build guide, section 10).
- A contrast test of the PC and phone colours.
- Your measurements on the laptop and the Asus: CPU and memory while streaming, tap to OBS, Panic to hidden (`spikes/RESULTS.md`).
- The Hindi words checked by a Hindi speaker.

## The count

- 41 design screens (42 to 82): 1 done (Home), 27 part built, 13 not started.
- 12 features from the first Python app to bring back.
- 6 help pages to make true today.
