# UX and motion study (5 December 2026)

The owner asked for a deep study: "make animations smooth; lots of things are not proper by user experience." This page is what was found in the 0.66.0 code and pictures, and the plan to fix it, in order. Nothing here is built yet. Each fix follows the style guide ([system.md](system.md)); each motion change is measured on the owner's laptop and phone before it ships (CLAUDE.md: light on old hardware).

## How it was studied

- **Every screen picture** in `docs/design/pc` and `docs/design/phone` (taken by `scripts/pc_shots.py` and `scripts/phone_shots.py`), read for what a first-time streamer sees and does.
- **The code**, counted for motion: the PC window has 8 animated properties in total (`animate` in `pc/app/ui/*.slint`: hover fades, the key panel, a switch's knob, one height). The phone has 3 (`animateFloatAsState`: a key's press dip, Panic's fill). The website has its own transitions in `design.css` and `site.css`.
- **The rules we already have:** the build guide's key states, the brand voice, the speed targets in CLAUDE.md, and the laws of UX already named in the old design pages (Hick: fewer choices at once; Fitts: big targets where the hand is; Doherty: an answer within about 400 ms; Jakob: work like the apps people know).

## What's wrong, by how much it hurts

### 1. Things appear and vanish with no motion (both apps)

On the PC, changing page, opening a dialog, a toast, the command palette (Ctrl+K) and the setup wizard all switch in one frame. On the phone, the Look sheet, changing tab or page, Preview, Plan, Focus and Levels do the same. With no motion, the eye loses where it was: a dialog "flashes" in, a new page looks like the same page with new words, and a sheet seems to come from nowhere.

The 0.66.0 key panel is the only motion that shows where something came from.

### 2. The phone's keys start too low (phone deck)

On a 360 × 640 phone (`small-medium.jpg`), three rows of chips sit above the keys: Preview / Plan / Focus / Levels, then the decks (Streaming / Meetings / Work), then the pages (Scenes / Sounds). That is about 40% of the screen before the first key, on the screen whose whole job is keys. Three rows of look-alike chips also don't say which row does what.

### 3. The PC says one thing and does another (Settings)

Settings opens with "Each change saves by itself", then shows **Save name** and **Save chats** buttons. People stop trusting the page: did my switch save, or does it need a button too?

### 4. Too many choices at once (first run)

The setup dialog's first step has six buttons: Find it for me, I don't use OBS, Do it by hand instead, Skip setup for now, Next: pair a phone, Later. **Skip setup for now** and **Later** do nearly the same thing. **Next** looks pressable before OBS is found. A new user has to read all six before acting.

### 5. Empty and zero states that look like data (PC Home)

While live, **Last stream** says "Live now" with a full-width bar for a 1-second stream, and "0 clips · 0 marks · 0 Mic Guard catches" chips. **Live now** is a tall card with one line in it. Zeros and empty space read as "something is broken" rather than "nothing yet".

### 6. Small things that add up

- **Key names wrap or are cut:** "Starting soon" and "Just chatting" wrap to two lines on Medium; "Live Hol…" and "42:10 · R…" are cut. A state cut in half breaks "never guess".
- **Back doesn't close the phone's sheet** (Android's Back gesture leaves the app's screen instead).
- **No answer while waiting:** a key shows "Switching…" after 150 ms (good), but buttons on the PC (Look again now, Save deck, Find it for me) show nothing until done.
- **Settings is one long page:** 19 groups in one scroll, no way to jump to a group except Ctrl+K.

## The motion plan

One small vocabulary, used the same way everywhere. Durations are the style guide's tokens: **quick** (120 ms) for a colour change, **calm** (200 ms) for something that moves. Every one is 0 with Reduce motion or Light effects, and on the phone with Effects › Light (which Auto picks on a slow phone).

| What | Motion | Duration |
| --- | --- | --- |
| A page opens (PC sidebar, phone tab or page) | The new page fades in and rises 8 px | calm |
| A dialog or the wizard opens | The dim fades in; the box fades in and grows from 96% | calm |
| A dialog closes | The reverse, a little faster | quick |
| A sheet (phone) or side panel (PC) | Slides from its edge; the dim fades | calm |
| A toast | Rises 12 px and fades in; fades out | calm in, quick out |
| A key is pressed | Dips to 97% at once, back on release (the phone already does this; add it on the PC) | quick |
| A key's state changes (Off → On air) | The state line and edge colour fade, never the name | quick |
| A number changes (timers, kbps) | No motion: numbers change in place, so they stay readable | — |
| Something is loading | A soft shimmer in the shape of what's coming (neither app has one yet), only after 300 ms, so quick answers never flash it | calm, repeating |

Never animated: Panic (it must be instant), anything that would delay a tap's answer, and live numbers.

**Cost on old hardware.** The PC window draws in software, so it redraws only what changes: a fade over a whole page redraws the whole page for each frame of the fade (12 frames at 60 fps for 200 ms). That is cheap for a moment, but must not run while live and idle. Before shipping, the owner measures the PC app's CPU while switching pages during a test stream; the target stays under 2% on average (CLAUDE.md). If it costs too much, page fades go to Light effects' off list first. On the phone, Compose animates on the graphics chip; the check is that the old Asus keeps the deck smooth while chat scrolls.

## The fixes, in order

| # | Fix | Where | Size |
| --- | --- | --- | --- |
| 1 | Motion for dialogs, the wizard, toasts and the phone's sheet, and Back closes the sheet | PC `app.slint`, `parts.slint`; phone `DeckScreen.kt` | Small |
| 2 | Page change motion on both apps; the PC key press dip | PC `app.slint`, `deck.slint`; phone `DeckScreen.kt` | Small |
| 3 | The phone deck's top: one row. The deck name becomes a button that opens a deck picker; Preview, Plan, Focus and Levels move into the sliders sheet or a "More" chip; the pages stay as the one row of tabs | Phone `DeckScreen.kt` | Medium |
| 4 | Settings saves everything by itself: remove Save name and Save chats (save when the box loses focus or after a short pause), and show "Saved" quietly beside the box | PC `settings.slint`, `ui.rs` | Small |
| 5 | Settings gets a list of groups at the top (or a short side list) that jumps to each | PC `settings.slint` | Medium |
| 6 | First run: three choices per step at most. Step 1: **Find it for me** (main), **I don't use OBS**, and a quiet **Set up later** link; Do it by hand moves under Find it for me's failure; Next appears only when the step is done | PC `setup.rs`, `app.slint` | Medium |
| 7 | Home: Last stream shows only after a stream ends; zero counts hide; Live now shrinks to fit what it says | PC `home.slint` | Small |
| 8 | Key names fit: shrink the name one step before wrapping, and give the state its own full line (cut only the name, never the state) | Both decks | Small |
| 9 | Buttons that wait say so: "Looking…", "Saving…" after 150 ms, as keys do | PC `parts.slint` (Button gets a busy state) | Small |

Fixes 1, 2, 4, 7 and 9 change no messages and can go in one batch. Fix 3 and 6 change how people move through the app and are worth a picture first. Fix 8 needs the phone shots at all five sizes and 200% text.

## What the owner checks on real hardware

1. Open and close a dialog, the wizard, the Look sheet and the key panel: does it feel smooth, and never slow?
2. During a test stream, switch PC pages for a minute: Task Manager's CPU for the app stays under 2% on average.
3. On the Asus: switch tabs and open the sheet while chat scrolls: no stutter.
4. Turn on Reduce motion (PC Settings) and Effects › Light (phone): everything still works, with no motion at all.

Results go in `spikes/RESULTS.md`.
