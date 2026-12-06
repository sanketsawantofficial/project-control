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

## Part 2: research, and where the look should go (5 December 2026)

The owner: "the user interface is okay, not good … recent technology like shadcn dashboards is professional: see the sidebar they use … similar apps use minimal-looking keys … we need a proper style with smooth animations." This part looks outward: what well-made tools do today, what fits this app, and what Slint and Compose can do. Sources are listed at the end; where a source couldn't be checked, it says so.

### What the well-made tools do

**Dashboards built on shadcn/ui** (the look the owner means). Their sidebar has three forms: a plain side panel, a *floating* one, and an *inset* one where the page sits as a rounded card inside the app's background. It collapses either off the screen or down to a strip of icons, with a toggle and a drag rail. Navigation is grouped under small labels, groups can fold, and the page open is marked by a soft filled row. The feel comes from restraint: neutral greys, one accent, thin edges, generous space, and the same small set of parts on every screen.

**Linear** (often named as the reference for calm tools). Its 2024 redesign rebuilt "hierarchy, balance and density" from the base layers. Its 2026 refresh aimed for "a calmer, more consistent interface" that is easier to scan, under the rule "don't compete for attention you haven't earned". Its website cut back colour sharply. Its 2025 phone apps added a frosted material for depth, without copying Apple's glass refraction.

**Phone control decks** (Elgato's Stream Deck Mobile, Touch Portal, Macro Deck). No source compared their layouts directly; the reviews found only say Elgato's app leads on polish and copying its hardware's look, Touch Portal on flexibility, and Macro Deck on being free and open. What's common in their store pictures: the screen is almost all keys, keys are plain squares with an icon and a short label, and settings live off the deck screen. That matches finding 2 above (our phone spends 40% of the screen on chips).

**Motion systems** (Material 3, Atlassian, others). Things that arrive use a *decelerating* curve (fast start, soft landing); things that leave use an *accelerating* one and are faster. Community token sets give Material 3's emphasised decelerate as `cubic-bezier(0.05, 0.7, 0.1, 1)` and accelerate as `cubic-bezier(0.3, 0, 0.8, 0.15)`; the official token page wasn't reachable, so check it before relying on the exact values. Durations are short for small things and longer only for large movement.

### What this means for us

| Area | Today | Direction |
| --- | --- | --- |
| **PC sidebar** | A flat column, grouped, with a status card on top | The *inset* form: the sidebar sits on the app's background and each page is a rounded card beside it. The status card shrinks to one line (a dot and "On air · OBS · 1 phone"). It folds to icons with a button (and below 1000 px wide by itself, as today), remembered |
| **PC pages** | Many cards, each with a border and gradient, all the same weight | Fewer boxes: group by space and a quiet heading, keep cards for things you act on. One clear main action per page. Numbers in the live strip get more room, labels get quieter |
| **Keys (both)** | Tall cards with an edge, icon, wrapped name and a state line; coloured edges when lit | *Minimal keys*: a flat square, a centred icon, one-line name under it, no edge until hovered or chosen. State as a small pill in the corner ("On air" red, "On" green) plus a lit edge only when live. Same key on PC and phone |
| **Phone deck** | Three rows of chips, then keys | One row: the deck name (a tap opens the deck list), the page tabs, the sliders button. Keys fill the rest. Plan, Focus, Levels and Preview move into a "More" sheet |
| **Colour** | Violet glow at the top, gradients on cards and buttons | Quieter: drop most gradients and the top glow (keep them for Neon Coast, where the mood is the point); colour mostly for state and the one main button |
| **Motion** | Almost none | The plan in Part 1, with the curves above: decelerate to arrive, accelerate (and faster) to leave |
| **Type** | IBM Plex, many sizes | Keep Plex; use only the five sizes in the style guide; tabular figures for live numbers |

### Can our tools do it?

- **Slint 1.19** (checked in its compiler source): animates any number or colour, including `opacity`, `transform-scale`, `transform-rotation`, position and size; takes `cubic-bezier(…)` curves and named ones (`ease-out-quart`, `ease-out-expo`, `ease-out-back`); `states` with `in` and `out` animations give different enter and leave motion. Enough for everything in the plan. The cost is the software renderer redrawing what moves: keep moving areas small and short, and measure CPU while live.
- **Compose**: `AnimatedVisibility`, `AnimatedContent` and `animate*AsState` come with Compose foundation, which the phone already uses: no new package. Animations run on the graphics chip.
- **The website**: CSS transitions, already in use; respect `prefers-reduced-motion`.

### Proposed plan for next week

| Day | Work | What you'll see |
| --- | --- | --- |
| 1 | The motion base: curve and duration tokens on all three, then dialogs, the wizard, toasts and the phone sheet animate; Back closes the sheet | Things slide and fade in instead of popping |
| 2 | Minimal keys on the PC and phone, the same design; state pills | A cleaner, more modern deck |
| 3 | The PC's inset sidebar that folds to icons; the one-line status; page change motion | The "professional dashboard" feel |
| 4 | The phone deck's one-row top with a More sheet; key names that fit | More keys on screen, less clutter |
| 5 | Calmer pages (Home without zeros, Settings that saves by itself with a jump list, a simpler first run); pictures in all looks; measure | A release to test |

Each day ends with all checks run and new pictures, and one release at the end of the week. Before day 2 and day 3, a picture of the new key and sidebar goes to the owner for a yes, since they change the look the most.

### Sources

- shadcn/ui sidebar: <https://ui.shadcn.com/docs/components/sidebar>, dashboard block: <https://ui.shadcn.com/blocks/dashboard>
- Linear: <https://linear.app/blog/how-we-redesigned-the-linear-ui>, <https://linear.app/now/behind-the-latest-design-refresh>, <https://linear.app/changelog/2026-03-12-ui-refresh>, <https://linear.app/changelog/2025-10-16-mobile-app-redesign>
- Phone control decks (Elgato's page first): <https://www.elgato.com/us/en/explorer/products/stream-deck/virtual-stream-deck-and-stream-deck-mobile-what-are-the-differences/>, <https://docs.technotim.com/posts/touchportal-vs-streamdeck/>, <https://alternativeto.net/software/elgato-stream-deck-mobile>
- Motion: <https://camoa.github.io/dev-guides/css/css-craft/motion-design-tokens>, <https://atlassian.design/foundations/motion/applying-motion>, <https://m1.material.io/motion/duration-easing.html>

## Part 3: the owner's layout (6 December 2026)

The owner's own design for the phone deck, the keys, the PC's page strip, a Gaming deck, the phone's bar on the PC, and drag and drop. Words in quotes are the owner's. Each item says what it changes and what it needs; nothing here is built yet.

### The phone deck: five bands

Upright, top to bottom:

| Band | What's in it |
| --- | --- |
| 1. Header | Profile picture, profile name, a gap, the deck picker ("Streaming ▾", "Work ▾", "Gaming ▾"), the settings button (the sliders sheet) |
| 2. Strip | Every tab in one sliding row: the deck's pages (Main, Vertical…), Chat, Sounds, Plan (timers), Focus, Levels, Preview. It scrolls sideways and wraps round ("rotating and loop"); the order is set on the PC with ‹ › or drag |
| 3. Keys | The deck's keys, as big as the space allows, in a proper grid (columns from the key size: Large 2, Medium 3, Small 4; List one a row) |
| 4. Page dots | One dot per page, the current one filled. Swipe the keys left or right to go to the next or last page; the dots follow. Tapping a dot jumps there |
| 5. Footer | The bar: Mic, up to two pinned keys, Undo, Panic |

On its side (landscape), the same five as columns, left to right: header and strip in a narrow column, keys in the middle, dots under the keys, the bar as a column on the right (Panic at the bottom corner, as today).

What it replaces: today's three rows of chips. Plan, Focus, Levels and Preview stop being separate buttons and become tabs in the strip; the deck picker moves into the header.

Needs:
- **Profile picture** is new: picked on the PC (Settings › Profile), shrunk to 96 × 96 on the PC (the `image` package already does this for key pictures), sent once in the deck message. A message change. No picture: the first letter of the name in a circle.
- **Swiping pages**: Compose's `HorizontalPager` (in Compose foundation, already used: no new package). Swiping never runs a key; a swipe that starts on a key cancels its tap.
- **Looping strip**: a sideways scroll that wraps round. With few tabs it doesn't loop (nothing to wrap).

### Keys that look made, not random

Today a key is a tall card with an edge and a gradient, the icon top left, the name below (often wrapping), the state in small type. On the PC, keys of different kinds look unrelated ("random").

The new key, the same on PC and phone:
- A square with medium corners, a flat fill a step above the page, no edge at rest.
- The **icon centred and large** (about 40% of the key), in the key's colour if it has one.
- The **name under it, one line**, shrinking one step before it is cut; never wrapping.
- **State as a small pill** in the top corner ("On air", "On", "Muted"), red, green or amber with its word. A live key also gets a thin coloured edge.
- **Pressed:** dips to 97% and darkens, at once. **Waiting:** the pill says "Switching…" after 150 ms (the rule we have).
- **Kinds by icon, not by shape:** scenes, sounds, mic, apps and folders share one shape; a folder adds a small corner mark.

### More icons, in better groups

Today: 60 icons in 5 groups (Stream, Sound, Apps, Layout, Work; `pc/app/src/icon_groups.rs`). Proposed: about 150 in 9 groups, drawn in the same style (outline, 1.8 line, round ends), each checked at 24 px:

| Group | Adds, for example |
| --- | --- |
| Scenes and sources | Camera, screen, window, game, browser, image, text, webcam off, picture in picture |
| Stream and record | Go live, end, pause, replay, clip, marker, chapter |
| Sound | Every mic and speaker state, music next/back, ducking, soundboard |
| Chat and community | Chat, poll, raid, shout-out, follow, subscribe, gift, emote only, slow mode |
| Gaming | Controller, trophy, skull, crosshair, map, timer, restart, save |
| Apps | Browser, folder, file, terminal, calculator, mail, calendar |
| Meetings and work | Camera off, raise hand, leave, share screen, lock, focus, coffee |
| Arrows and layout | Next, back, up, down, page, grid, folder in, folder out |
| Status and signs | Check, cross, warning, info, heart, star, fire, flag |

The icons are our own drawings in the Lucide style (as now), never copied art. Names stay plain words, so search ("mic", "camera") finds them.

### The PC page strip: one chip per page

The owner: "[ ‹ , page name, edit icon (rename), eye icon (hide on mobile), › ]". In Edit deck each page chip becomes:

`‹  Main  ✎  👁  ›`

- **‹ ›** move it (as today).
- **✎** renames it in place: the name becomes a field; Enter keeps, Esc cancels. The separate rename bar under the strip goes.
- **👁** shows or hides the page on phones (crossed out when hidden; the PC still shows it, dimmed). Never all hidden.
- The same chip for the deck strip (Streaming, Meetings, Work, Gaming), with ✎ and a delete in its menu.
- Sounds and Chat get the same chip, without ✎.

### A Gaming deck

A new template beside Streaming, Meetings and Work: scenes (Gameplay, BRB, Starting soon), Mic, Save clip, Mark this moment, Replay, Sounds, Chat, and keys for the game's own shortcuts left to fill. It joins the deck picker on the phone.

### The phone's bar, on the PC's Deck page

Under the keys on the PC's Deck page, a **Bar** section shows the phone's footer as it will look: Mic, the pinned keys, Undo, Panic. In Edit deck:
- **+** adds a key to the bar (up to two, as today), by picking or by dragging a key down onto it.
- A **pencil on Panic's corner** opens the side panel for Panic: what it hides and mutes and which side of the phone it sits on: today's Settings › Panic rows and the phone's Panic side, moved to where Panic is. Panic stays free and always on the bar.

### Drag and drop

- **Keys (PC):** in Edit deck, drag a key to a new place; the others move aside (calm motion). Drag onto a folder to put it in; onto the bar to pin it. Slint 1.19 has `DragArea` and `DropArea`, so no new package. ‹ › and Earlier/Later stay for the keyboard.
- **Keys (phone):** a long press lifts the key in Edit; drag to reorder. Off while live.
- **Sounds and routines:** the same drag on their lists to change the order. "Earlier" and "Later" stay for the keyboard and screen readers.

### Order to build

| Step | Work | Why this order |
| --- | --- | --- |
| 1 | The new key on PC and phone, and the motion base | Everything else is drawn with it |
| 2 | The phone deck's five bands, page dots and swipe | The biggest change people feel |
| 3 | The PC page chip (‹ name ✎ 👁 ›) and deck chips | Removes the rename bar; small |
| 4 | The Bar section with Panic's pencil and side panel | Uses the side panel from 0.66.0 |
| 5 | Drag and drop for keys, sounds and routines | Needs the new key first |
| 6 | The Gaming deck and the larger icon set | Content, not structure |
| 7 | Profile picture (a message change) | Needs a decision on size and storage first |

A picture of steps 1 and 2 goes to the owner before they're built across every screen.
