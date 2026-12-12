# The plan

Everything the owner asked for, once each, in the order we build it. Every item has a number (phase.item) that stays the same, so "do 4.2" always means the same thing. New wishes get the next free number in the phase they belong to; the Inbox at the end records who asked and when.

**Now:** the 12 Dec list below, researched (12 Dec, full effort): each item's details are in [plan-12-dec.md](plan-12-dec.md). Next: build it in order, one item per batch at medium effort: 6.63 is built; next 6.65. 6.53 and 6.54 are released to `develop`; 6.55 to 6.58 and 6.63 are built and wait for the owner's "push". The owner still tries 0.71.0: 8.2, 8.4, 8.5; 8.3 after each release.

**Order of phases:** 1, 2, 4, 9, 5, 6, 7; 3 with the next major release; 8 when the owner tries it.

Status words: **Done** (with the release), **Now**, **Next**, **To do**, **Waits** (on the owner or a decision).

## The 12 Dec list

Everything the owner asked for on 12 Dec that is not built yet, in the order to build it: shared parts first, so later items reuse them. Each item's research and details are in [plan-12-dec.md](plan-12-dec.md) (the Details column); build from there, not from the rows below.

| Order | Item | What | Needs first | Details |
| --- | --- | --- | --- | --- |
| **A. Shared parts** | | | | |
| 1 | 6.63 | Side editor frame: header, content that scrolls, footer with Cancel and Save (built) | none | [details](plan-12-dec.md#663-side-editors-header-content-footer) |
| 2 | 6.65 | Better forms, and a stepper on forms with steps (built) | 6.63 | [details](plan-12-dec.md#665-better-forms-and-a-stepper) |
| 3 | 6.60 | Drag and drop with a landing box, then in more places | none | [details](plan-12-dec.md#660-drag-and-drop-with-a-landing-box) |
| 4 | 6.66 | A ? help button on every page, ⓘ on hard settings | 6.63 | [details](plan-12-dec.md#666-a-help-button-on-every-page) |
| **B. The Deck page** | | | | |
| 5 | 6.64 | "Comes up by itself" into the deck tab's ⋯ menu | 6.63 | [details](plan-12-dec.md#664-comes-up-by-itself-out-of-the-way) |
| 6 | 6.67 | Live now as one slim line | none (a time per stream after 6.68) | [details](plan-12-dec.md#667-live-now-in-one-slim-line) |
| 7 | 6.70 | Pick the type, then the action; a key's steps as a tidy card list | 6.63, 6.65, 6.60 | [details](plan-12-dec.md#670-picking-what-a-key-does-its-steps-as-cards) |
| 8 | 6.62 | Panic in the side editor, a numbered list | 6.63, 6.70 (its vertical safe scene comes with 6.68) | [details](plan-12-dec.md#662-panic-in-the-side-editor) |
| 9 | 6.61 | Add keys straight onto the phone's bar; per page or the same | 6.70 | [details](plan-12-dec.md#661-the-phones-bar-keys-straight-onto-it-per-page-or-the-same) |
| 10 | 6.59 | Bulk edit: pick several, change them together | 6.60 | [details](plan-12-dec.md#659-bulk-edit) |
| **C. Streaming** | | | | |
| 11 | 6.68 | Live means any stream: horizontal, vertical, several; Panic and figures for each | none | [details](plan-12-dec.md#668-live-means-any-stream) |
| 12 | 6.69 | More streaming apps (Meld, XSplit, PRISM, Wirecast), safety parts for each | 6.68 | [details](plan-12-dec.md#669-more-streaming-apps) |
| **D. Quick and easy** | | | | |
| 13 | 6.71 | Fewer steps everywhere; templates for every part; quick setup from OBS | all above | [details](plan-12-dec.md#671-fewer-steps-and-templates-for-everything) |

Built and waiting for "push": 6.55 folder tabs, 6.56 the health card's rings, 6.57 dots on a phone on its side, 6.58 pages that loop.

## How every item is done

1. **Research first:** how well-made tools handle it, and the standard that covers it (WCAG 2.2 AA, Nielsen's 10 heuristics, Material 3 on the phone, Fluent 2 on the PC). The sources go in the item's notes or in `docs/design/`.
2. **Build it whole:** every state (empty, loading, error, offline), every look, every size.
3. **Walk the real flow** with screenshots, not only the screen that changed.
4. **Check:** `npm run check:changed`; new pictures if a screen changed.
5. **Mark it Done here**, with the release it went out in.

A wish that arrives during an item gets one Inbox row with its plan item, and nothing else: no research, no code, until the plan reaches that item. The item in hand is finished and shipped first.

## Where work goes on GitHub

- Every item goes into `develop` by pull request, checked on the computer that made it. That costs no GitHub minutes.
- `develop` goes into `main` only for a large batch, or when the owner asks. That pull request runs GitHub's checks and builds the downloads, and it raises `VERSION`.
- GitHub's checks run only on pull requests into `main`; a second push cancels the run before it; the Windows build runs once to check and once to make the download, which is the minimum for an installer that's tested.

- **Focus (owner, 10 Dec):** the Windows app, the Android app and the website. Anything for Linux, iPhone or Mac waits until after a major release: the owner and the testers use the Windows app. The website changes only with a major release, not after each item; the apps are done properly first.

## Phase 1: how we work

| # | Item | Status |
| --- | --- | --- |
| 1.1 | One command for every check: `npm run check`, and `npm run check:changed` for only what a change touches. One line per step, the log only when a step fails | Done (0.67.0) |
| 1.2 | The rules above: research first, build whole, walk the flow, check; new wishes into the Inbox | Done (0.67.0) |
| 1.3 | No Python left: checks and scripts in Node | Done (0.66.1) |
| 1.4 | One plan (this page) with fixed numbers; work into `develop`, `main` only for large batches or when asked | Done (0.67.0) |
| 1.5 | Less to read each session: `decisions.md` keeps the open decisions at the top and the entries since the rebuild (27 November); the first app's entries moved to `decisions-archive.md` (1,038 lines down to 484) | Done (0.67.0) |
| 1.6 | Old docs: `architecture.md` now describes today's apps (the first app's stack, phone page and JavaScript signing are gone); `remaining.md`, a finished list, is removed and its open items are 8.4, 8.5 and L.1. `rebuild.md` stays: its rules and checks still hold | Done (0.67.0) |
| 1.7 | **One command to send work into `develop`:** `npm run ship -- <branch> "<title>" "<what changed>"` checks what changed, commits, pushes, opens and merges the pull request, and returns to `develop` with the branch deleted; it stops before committing if a check fails | Done (0.67.0) |

## Phase 2: clear out the old code

| # | Item | Status |
| --- | --- | --- |
| 2.1 | The Version check no longer falls back to the first app's file; the install guide's old note | Done (0.67.0) |
| 2.2 | Unused files: checked every website file, Studio page and picture; all are used (the picture scripts and the Studio list them by name), so nothing went | Done (0.67.0) |
| 2.3 | 18 code comments in `pc/` that pointed at the first app's files now say what the code does; four Cargo files wrongly said the version came from a Python file | Done (0.67.0) |
| 2.4 | The installer no longer removes the first app (the owner's laptop is past it); its release note says so | Done (0.67.0) |
| 2.5 | The PC app's offer to bring decks and sounds over from the first app is gone: the code, the first-run screen, the old app's typed OBS password, and their tests. Decks in the old file format still load (a worked example checks it) | Done (0.67.0) |
| 2.6 | **Clean, shared code** (owner, 10 Dec): repeated numbers, words and shapes become named constants, enums, functions and shared components (Slint components, Compose composables, Astro components), so each thing is defined once and easy to change; follows 4.11 | Done: text roles on the PC and phone, phone `Shapes`, the website's `PageHead` and `Brand`, checked by `tests/tokens.test.mjs`. Then the rest: every PC corner from the theme (a new extra small corner, 4, on all three) or half the size for round ends, the phone picture's corners named, the white on solid colours and the "Your own" swatch named in the theme, checked by the same test. Tones and kinds stay as words: they cross into Rust and the phone as text, so an enum would only be renamed at each edge |

## Phase 3: the website

| # | Item | Status |
| --- | --- | --- |
| 3.1 | What's new shows the last four release notes in users' words, never a placeholder | Done (0.67.0) |
| 3.2 | Sections that fade in on scroll show without the script and with Reduce motion (checked) | Done |
| 3.3 | The hero badge wraps badly on a phone ("Works with OBS Studio, or / without") | Done: "Free · Windows and Android · No account", one line on a phone |
| 3.4 | The home page is about 13,600 px tall on a phone (11 sections): keep 5 to 7, move the rest to Docs | Done: 7 parts (What it is, How it works, Try it, On your phone, Features, What's new and help, Download); 14,200 px down to 11,500 px on a 390 px phone. Who it's for went to Docs home, Why trust it to Privacy (one answer in Quick answers points there), the laptop app's tabs left (the hero shows the PC app; the guide has its pictures). The website's PC pictures are today's |
| 3.5 | Awkward words: "A new name, so here is exactly what it does and doesn't do" | Done: that heading left with its part; "a phone page" (gone since the Android app) is now "an Android app" on the home page and in the terms; the guide no longer says OBS is needed |
| 3.6 | Walk the whole journey with a screenshot at each step: website → download → Windows warning → install → first run → pair → first tap → OBS closed → phone lost | Done: [design/journey.md](design/journey.md), a picture per step; fixed on the way: menus pointing at parts that left, the guide's OBS line, the phone's "Lost the PC" (now says the stream carries on and it tries again by itself). The Windows warning and install are the owner's to check |

## Phase 4: the new look, both apps

The base every screen is drawn with, so it comes before the layouts. Pictures go to the owner for a yes before 4.3 and 4.4 are built everywhere.

| # | Item | Status |
| --- | --- | --- |
| 4.1 | AMOLED Black, the default look: pure black, neutral grey cards, soft white words, no glow; paired phones follow; every look kept after a restart | Done (0.67.0) |
| 4.2 | **Every size and rotation:** research (Material 3 size classes, Fluent 2, Elgato's and Touch Portal's phone decks, Discord, Spotify, Linear) and the size table both apps follow are in [design/sizes.md](design/sizes.md); pictures at seven sizes, upright and on their side (`PhoneShots.everySize`). First fix built: one line on top, tools behind More, the deck name picks the deck; a phone on its side shows two full rows of keys instead of one half-cut row | Done (0.67.0) |
| 4.3 | **A minimal look:** icons, indicators and colour by default, words only where a name is needed (owner, 10 Dec); fewer borders and boxes (space itself is 4.7); one accent; quiet type; every size from a rule, never a share. Research Fluent 2, Material 3, Linear, Things. Done so far (0.67.0): the phone's bar, icon squares of 56 dp with Panic filling the rest, words off by default (Look › This phone › Words on the bar), screen readers still hear every name. On the PC in AMOLED Black, cards lose their outline and stand apart by a lighter tone (Material 3 tonal surfaces); text boxes, switches and tabs keep theirs for WCAG 1.4.11; a test keeps cards visible on a cheap screen. The phone's own look (before pairing, or with a light look on the PC) is AMOLED Black too; Midnight now reaches the phone when picked. Settings: help lines are quiet words, not boxes inside cards (warnings keep their amber box); section icons are grey, so violet means only something you can click | Done (0.67.0) |
| 4.7 | **Spacing that breathes:** one spacing scale (4, 8, 12, 16, 24, 32, 48) used everywhere, page margins and section gaps sized to the window, content kept to a readable width on wide screens instead of filling every inch; checked on every PC page and phone screen. PC: margins from the window's width (16, 24, 32, 40 px at Fluent 2's breakpoints 640, 1008, 1440), content stops at 1240 px and sits centred past it (Settings stays left at 960), page gaps 16 px. Phone: 16 dp at the sides, 24 dp on a tablet or open foldable (Material 3), 12 dp top and bottom | Done (0.67.0) |
| 4.4 | **The new minimal key**, the same on PC and phone: soft rounded square, no outline, icon over name, centred; names shrink before they wrap. **Scene keys** show only the scene name, centred, semibold, no icon. **On air** is a red dot and a red frame; on a filled green dot; off a hollow ring (shape and colour; screen readers still hear the words). Hold keys show a small hand. Every action has its own meaningful icon (19 new ones, the same in both apps: end stream, snap left and right, full size, other screen, selection, snapping, fit, move, transform, deselect, wait, break, plan, processor, sending speed, desk sign, game pad). The mini deck over games draws its keys the same way. All pictures are taken in the default look | Done (0.67.0) |
| 4.5 | **Key style setting:** soft gradient (one colour fading lighter at the top, like a minimal icon pack), solid, or outline only (plain black is Outline on AMOLED Black: a black key with a thin edge, since a black key with no edge vanishes on a black screen). Settings › Look › Keys; Soft is the default. On the PC (the Deck page and the mini deck, which now also takes the PC's look instead of always Midnight) and on paired phones | Done (0.67.0) |
| 4.6 | **Motion:** curve and duration tokens on all three; dialogs, the first-run wizard, toasts and the phone's sheet slide and fade; Back closes the sheet; pages slide; the PC key dips when pressed. Off with Reduce motion. PC done: pages, dialogs, the command palette and the toast fade in over 200 ms on Material 3's emphasized-decelerate curve; a pressed key gets Material 3's pressed tint (the Deck page and the mini deck); none of it with Reduce motion or Light effects. Pages fade rather than slide (Material 3: top-level pages fade through). Phone: the Look sheet rises and fades in (300 ms), keys dip when pressed (they did already), and Back closes what you opened, the top one first (the sheet, the deck list, More, Levels, Plan, Focus, Sounds, Chat), never a page the phone opens on; nothing moves with Effects off. The phone's note line moves with 5.5, which decides when it shows at all | Done (0.67.0) |
| 4.8 | **Dialogs done properly** (owner, 10 Dec): every pop-up has a header (a clear title and a close ×), its content, and a footer whose buttons say what they do ("Remove deck", not "OK"); Esc closes; the same on PC and phone (Fluent 2 and Material 3 dialogs) | Done (0.67.0): one `Dialog` part on the PC (header with title, a line and ×; content; a footer band with named buttons, the main one last); Go live?, Keep running?, the countdown and Pair this phone? use it, and the side panel shares its ×. On the phone the sheet already has its title, × and Back; small yes/no questions stay inline beside what they remove |
| 4.9 | **Tooltips and info buttons** (owner, 10 Dec): a tooltip on every icon-only button and every major control, and an (i) beside major settings that explains it in one or two plain lines; basic things get none | Done (0.67.0): tooltips through Slint's own `Tooltip` in our `TipBox`: every described button (Panic, Go live, Edit deck, Add a phone, Back up now…), the ×, the window buttons, the fold button, the deck's arrows, and each page's name when the sidebar is folded. An (i) beside 16 bigger settings with one or two plain lines. On the phone a long press on an icon-only tool shows its name |
| 4.10 | **Standard form controls** (owner, 10 Dec): text boxes, radio buttons, checkboxes, switches, drop-downs, sliders, file and date pickers drawn to one professional standard (Fluent 2 on the PC, Material 3 on the phone, the same on the website): sizes, focus ring, error and disabled states, labels. **As the owner's sample (10 Dec):** label above the box, a rounded dark field with a bright accent focus ring, a drop-down list in a raised panel with the row under the mouse lit, tags as coloured chips with ×, a box with a fixed prefix (https://), steppers with units, a segmented control, checkboxes (empty, ticked, part), switches with a word beside them, an icon toggle, a slider, a full-width main button. The phone's on/off controls differ today (Focus's boxed Off, Preview's Off/On pair): one switch, as the PC's | Done on the PC and phone (0.67.0): `controls.slint` holds TextField (prefix, unit, error, accent focus ring), Select (raised list, lit row, tick), Check (empty, ticked, part), Switch, Segmented, Stepper and Tag; every box, drop-down and tick box in the window uses them. The phone's on/off settings are one `SwitchRow` with the word beside the switch. The website's forms wait for phase 3 |
| 4.11 | **One design system for all three** (owner, 10 Dec): the same spacing, margins, padding, type sizes, corner roundness and colours in the PC app, the phone app and the website, from one token list; every text and icon colour at least WCAG AA (AAA for body text where it can be), checked by a test | Done (0.67.0): `docs/design/tokens.json` holds spacing, corners, a nine-step type scale (12 to 40), motion, the tap target and the contrast targets; the PC (`Theme.type-…`), the phone (`Type.…`, `Motion`) and the website (`--type-…`) carry exactly those, and every word in both apps is sized from the scale (`tests/tokens.test.mjs`). Body text is checked at AAA (7:1) |
| 4.12 | **Logo and app icons** (owner, 10 Dec): a new KreZ mark, drawn from scratch in the style of the owner's sample (a bold, geometric K whose strokes sweep like a Z, white on black); the sample is a watermarked stock logo, so it is a reference for the style only and is never traced or copied. From the one mark: the PC app's icon (.ico at every Windows size, the window, taskbar, tray and installer), the Android launcher icon (adaptive, with a monochrome layer), the website's favicon and header | Done (0.68): redrawn 11 Dec as a pixel KZ, orange on black; the mark in `docs/design/logo/`; every icon from `scripts/logo.mjs` |
| 4.13 | **White space** (owner, 10 Dec): both apps get room to breathe: more padding inside cards and panels, bigger gaps between sections and groups, more line spacing, fewer things per row; drawn from 4.11's spacing scale | Done (0.67.0): every gap on the 4 px grid in both apps (206 off-grid gaps moved); cards 20 px inside, Settings sections 24 px, 24 px between groups on every PC page, settings rows 64 px; on the phone each group's label has 20 dp above it. The phone's screens get their full redraw in 5.7 |
| 4.14 | **Rounded icons** (owner, 11 Dec): no sharp corners in any icon in the PC app, the phone app or the website; round ends and joins were already there, so every corner where two straight lines meet inside an icon gets a small curve (2 on the 24 grid) | Done: `scripts/round-icons.mjs` rounds the 150 shared icons (PC and phone, kept identical), the theme icons, the icons inside PC pages and the website; the logo stays as drawn |
| 4.15 | **A fresh, modern look for both apps** (owner, 11 Dec: "feels like a 90s app"): a short look at how new apps lay things out (Raycast, Linear, Arc, Discord), written as tokens and shared parts in the build guide and built into the shared parts (theme, cards, the sidebar and top bar, the phone theme), so every screen changes at once; the pictures are the apps own shots  The owner's samples (11 Dec): neutral charcoal greys, not purple-tinted; the sidebar and pages as soft rounded panels inset from the window edge; a logo tile at the sidebar's top and nav in labelled groups; pill tabs and segmented controls whose chosen one is filled (white or the accent); thick slider tracks with the value in a small mono tag; settings as label-left, control-right rows with thin dividers; cards with a 1 px border and 16 px corners; the profile picture at the top right or the sidebar's foot | Done (0.68) |
| 4.16 | **The owner's logo** (owner, 11 Dec, `docs/design/logo/owner-logo.webp`): a K and Z of slanted white bars with orange-to-amber sweeps, replacing the pixel KZ; redrawn as a clean vector in `docs/design/logo/`, then every icon from `scripts/logo.mjs` (PC .ico, Android launcher with a monochrome layer, favicon, the sidebar and website header) | Done: redrawn as four vector layers in `scripts/logo.mjs`; the PC window, taskbar, tray and installer icon, the phone launcher (with its monochrome layer), the website favicon, header and app icons |

## Phase 5: the phone deck

| # | Item | Status |
| --- | --- | --- |
| 5.1 | **Five bands:** header (picture, name, settings), **one row** that holds the tools (Preview, Plan, Focus, Levels), the decks and the pages together, scrolls sideways and loops round (owner, 10 Dec), big keys that fill the height, page dots with swipe, the footer bar with Panic | Done: one row on the phone holds the tools as icons (Preview, Plan, Focus, Levels), the pages (with Sounds and Chat) and the decks, each group apart by a short line, and loops round when it is wider than the screen (screen readers hear each chip once); More and the deck picker are gone; keys fill the height (never under their minimum, and square: never taller than wide); a sideways swipe turns the page, with page dots under the keys. The profile picture is in too (5.3) |
| 5.2 | **Landscape that works:** two full rows of keys, nothing cut off (done in 4.2, 0.67.0); keys fill the height (5.1); still to do: the bar as a slimmer rail | Done: two full rows on its side (4.2), keys fill the height (5.1), and the bar is a slim rail one button (56 dp) wide |
| 5.3 | Profile picture in the header: needs a decision on size and where it's kept | Done: picked on the PC in Settings › Profile (PNG or JPEG), made 96 px and kept in the app's own `pictures` folder, sent to phones like a key picture; the phone shows it round beside the deck's name, or the first letter of the name in the person's colour, or nothing when there is no name. It never leaves the PC and the phones |
| 5.4 | **Full screen:** the phone's status and navigation bars hide while the deck is open, a swipe from the edge shows them for a moment (Android's immersive mode); keys stay clear of the camera cut-out; a setting turns it off | Done: full screen is on from the start (Look › This phone › Full screen turns it off); the bars hide only while the deck is open (pairing keeps them), a swipe from the edge shows them for a moment, and keys stay inside the safe area clear of the camera cut-out. Check on the Asus: the bars hide, and come back with a swipe |
| 5.5 | **Fewer pop-ups on the phone:** a note shows only when it tells you something you can't see on the key (a failure, a held safety warning); a key that answers with its own light needs no note; notes never sit over the keys you tap next (Material 3 snackbar rules) | Done: a tap that worked answers on its key (its light, or Done for a moment on a key without one), never in a note; On air needs no note; a note (a failure, a timer, Waiting for PC) takes the deck's top line for 4 s and goes by itself, so nothing moves and nothing sits over the keys (before, notes never went away) |
| 5.6 | **Three keys a row, icons first:** a phone upright shows three keys across by default (two only when the keys would drop under 96 dp); a key with a clear icon (clip, go live, record, mic, mark…) shows the icon alone, its name only with Show words and always to screen readers; scenes, text and keys without a meaningful icon keep their name | Done: upright phones show three keys across at Large and Medium (two only under 96 dp a key); the PC marks well-known actions (go live, record, clip, mark, mic, camera, hand, copy, undo…) that need nothing picked (only as the app made them: your own name or icon always shows, and two keys with one icon on a page keep their names), and the phone shows those as the icon alone, a size up; Show words brings names back, screen readers always hear them |
| 5.7 | **The phone's look and feel** (owner, 10 Dec): Text size as an A to A slider on the phone too; every phone screen (pairing, the deck, the sheet, Look, Levels, Preview, Plan, chat) redrawn with 4.11's tokens and 4.13's white space, so it feels as finished as the PC app | Done (0.67.0): Text size an A to A slider with five stops (each phone keeps its own, 100 to 200%: bigger than the PC's, for a phone across the desk); pairing with an icon, a clear title and the buttons at the bottom; Levels as one card per sound (name and level on one line, −, the dial and + as 44 dp buttons, a full-width Mute); Mic Guard's answers as one main button and equal halves; chat as wrapping paragraphs with a site tag and room between lines; labels on every group of the Look sheet. Shared `StepSlider` and `SquareButton` in `Controls.kt`. The phone's switches wait for 4.10 |
| 5.8 | **The phone dock** (owner, 11 Dec): the dock can hold tools (Sounds, Chat, Levels, Preview) as well as pinned keys, within its width; on its side the rail sits left or right. Upright it stays at the bottom: a side rail upright takes about 56 dp and pushes three keys across under the 96 dp minimum. One setting for the side, merged with Panic in the bar. Material 3 navigation bar and rail. Tools only open pages already on the phone: never a key that runs a program, shortcut or website | Done: Look › Tools in the dock (up to 2): Sounds, Chat, Preview, Plan, Focus, Levels, each shown only when the phone has that page; the dock's squares shrink to fit (never under 44 dp); when even that is too many, tools leave first, then pins, never the mic, Undo or Panic; a tab hidden on the PC or phone takes its tool with it. Look › Panic, and the dock on its side: Left puts Panic first upright and the rail on the left on its side |
| 5.9 | **The phone's Look sheet in sections** (owner, 11 Dec): one long list today; grouped under headers (Keys, Dock, Text and language, Effects), as a Material 3 sheet with section labels | Done: six sections, each a line and a heading screen readers jump by: Keys (size, words, pages), Dock (Panic's side, bar keys, tools), Text and language, Screen (full screen, upright, screen on, dim, effects), While live (buzz, pop-ups, pictures, levels, tally light, desk sign), This phone (name, unpair) |
| 5.10 | **Swipe between pages:** a left or right swipe changes page anywhere on the keys and on the page dots, Sounds and Chat included; bigger dots you can tap; the page's name shows for a moment as it changes | Done (0.68) |
| 5.11 | **Sound names readable on the phone:** larger text, the whole name on up to two lines, … only when very long | Done (0.68) |
| 5.12 | **Background glow on the phone:** the same soft accent glow behind its screens, with the PC's switch | Done (0.68) |
| 5.13 | **Phone settings in a sheet:** tapping your picture or the app's logo opens settings with tabs (Look, Sounds, Phone, About); the settings button leaves the top bar for more room | Done: your picture or the logo opens Settings with five tabs (Look, Dock, Screen, While live, This phone); the sliders button is gone; arranging and hiding pages left the phone (owner, 11 Dec: a PC job), pages follow the PC's order |

## Phase 6: the PC app's pages

| # | Item | Status |
| --- | --- | --- |
| 6.1 | **The same one row on the PC** (tools, decks, pages), scrolling; in Edit deck each chip gets an **eye** (hide on phones) and a **pencil** (rename) icon, and ‹ › to move it (owner, 10 Dec) | Done: the Deck page has one row as on the phone, the pages (with Sounds and Chat), a short line, then the decks (each with a deck mark), scrolling sideways when wide; in Edit deck Sounds and Chat carry an eye (hide or show on phones), the page and deck you are on carry a pencil that opens their name and Remove, and ‹ › move tabs; the line "On your phones now…" is gone (only "This deck isn't on your phones now" shows) |
| 6.2 | The Bar section on the Deck page, with a pencil on Panic that opens its side panel | Done: the Deck page shows the phone's bar as phones draw it (the mic, your pins, Panic filling the rest), in view and in Edit deck; while editing each pin has × to unpin; the pencil on Panic opens Settings (its own side panel comes with 6.7) |
| 6.3 | The inset sidebar that folds to icons, and a one-line status. **A proper end to the sidebar** (owner, 10 Dec): Settings, About and the fold button sit together at the bottom, with the version; no empty gap above About | Done (the fold button moved to the top bar in 6.6) |
| 6.4 | Calmer pages: Settings saves by itself with a jump list; Home hides zeros and shows Last stream only after one; waiting buttons say "Saving…" | Done |
| 6.5 | A simpler first run: three choices per step at most | Done: three uses in sight (Work, Streaming, Gaming; More shows the rest), three starting decks (See all shows the rest, without the long key lists), Skip setup as a link, and two buttons at most at the bottom: Back and the way on, which says "OBS later" or "Pair later" when that can wait; Try it offers two next things |
| 6.6 | **One top bar:** the app's own bar replaces the Windows title bar, so the window has more room. It must keep what Windows users expect: drag to move, double-click to maximise, Snap layouts on the maximise button (Windows 11), the minimise, maximise and close buttons at the right size, and a thin edge to resize. Research how VS Code, Discord, Spotify and Windows Terminal do it. **In it, left to right** (owner, 10 Dec): the sidebar fold button, the search box (Find anything, moved out of the sidebar), the on-air chip (moved out of the sidebar), then minimise, maximise and close | Done: the bar holds the fold button and the name, Find anything, the on-air chip, then minimise, maximise (Restore when maximised) and close; Windows moves, snaps, maximises and resizes the window through it (the hit test is tested; the Windows part waits for the laptop, try-the-app step 72); Settings › The window › Use Windows' title bar is the way back |
| 6.7 | **Side panels (docks):** settings and edits open in a panel beside the page, not a new page, so you see the deck while you change it; the sidebar used fully (sections, the fold, quick switches); Panic's pencil on the Deck page opens Panic's settings in a panel | Done: a side panel (a header with the name and ×, the settings, then All settings and Done; Esc closes) opens beside the page; What Panic does on the Deck page opens Panic's settings in it, the same part Settings uses; the sidebar has a Mic Guard quick switch above Settings. More panels (Mic Guard, a key's settings) reuse it as their screens are redone |
| 6.8 | **The phone on the PC** (owner, 10 Dec): the Deck page shows the keys as the phone lays them out, the same fixed columns and rows (three across upright, three rows on its side) and the same pages, inside a phone-shaped preview with the dock, as other deck apps show their device; upright and on its side | Done: the Deck page shows the page's keys inside a phone's frame, three across upright or three rows on its side (Upright / On its side), with the deck's name, the pages, and the dock (mic, pins, Panic); keys that don't fit say how many wait below; Edit deck keeps the full grid and the bar's pins |
| 6.9 | **Settings by module** (owner, 10 Dec): at the top of Settings, a card per module (OBS Studio, Mic Guard, Panic, Chat, Sounds, Show plan, Alerts, On top of your games…) with a big on/off switch; only the settings of the modules that are on show below, and the jump list follows. **Look as picture boxes:** each look a small preview card to pick, as most apps do, not a list. **As the owner's sample (10 Dec):** Light, Dark and Auto as preview cards; the accent as a row of colour dots (the picked one ringed); **Text size** as an A to A slider with steps at the common sizes (for example 12, 14, 16, 18, 20 px), on the PC and phone | Done on the PC (0.67.0): What you use (seven modules, big switches; OBS and Mic Guard switch the thing itself, the rest put their sections and jump-list lines away), looks as picture cards, accent dots, Text size A to A in four steps (90, 100, 110, 120%). Each phone keeps its own text size (5.7) |
| 6.10 | **Panels on the Deck page** (owner, 11 Dec: "right left bottom docks"): beside the phone picture, where the page was empty, panels like OBS Studio's docks: Mic (its state and Mic Guard), Sounds (play one, Stop all), What happened, Before you go live (when the deck streams). A **Panels** button picks which show, and where: beside the phone or under it; kept after a restart. Not on the left: the sidebar is there. Beside the phone while a 320 px panel fits next to it, under it otherwise, in two columns. Reuses Home's cards; no new package, nothing new is read | Done: Mic and What happened show at first; the Sounds panel shows the first eight sounds |
| 6.11 | **Settings: the common ones first** (owner, 11 Dec): rarely changed sections go under a **More settings** fold at the end of Settings: Security, Decks in files and backups, The window, Starting and updates, Effects, Remove and reset. Jump to still lists them and opens the fold; the page starts with what people change | Done |
| 6.12 | **Calmer Deck page:** Work now leaves (the deck on the phones and the phones connected are in the top bar and on Phones); in Edit deck, Comes up by itself is one line with Set up, opened only when wanted | Done |
| 6.13 | **The tab bar in Edit deck:** a page or deck is renamed in place (its name becomes a text box), not in a row of its own; each tab has one always-visible ⋯ button with Rename, Change icon, Move left / right, Hide on phones (Sounds, Chat) and Remove, instead of arrows and pencils that show only on the chosen tab; then look at the whole bar (New page, New deck) for more to improve | Done: every tab in Edit deck has an always-visible ⋯ with Rename (in place: the name becomes a text box; Enter or leaving it keeps it), Move left, Move right, Hide or Show on phones (Sounds, Chat) and Remove; the arrows, pencils and the rename rows are gone. Pages have no icon to change yet |
| 6.14 | **What happened off the Deck page:** the log leaves the Deck page and its Panels menu; it stays on Home | Done: What happened left the Deck page and its Panels menu (Mic, Sounds, Before you go live remain; Mic shows at first); an older settings file's choice of it is dropped. Home keeps it |
| 6.15 | **The phone picture on the PC, readable:** names never break mid-word (whole words, … when too long), the state ring never sits on a name | Done: the phone on its side is drawn bigger (640 × 320) with the name and pages on one line, as on the phone, so keys are about 75 px; small keys keep the state mark in the corner with room above the name, so it never sits on a word |
| 6.16 | **The Sounds page:** Show as becomes a view switch (grid and list icons) at the top right; Play both and Quieter music move into a Sound settings menu; Stop says Stop all sounds; the volume gets a slider between − and + ; every pad has an always-visible ⋯ (Rename, Volume, Change file, Remove), and the 100% under each name leaves (a pad shows its volume only when it isn't 100%) | Done: view switch, Sound settings menu, slider with − and +, Stop all sounds, ⋯ per pad (Rename, Louder, Quieter, More settings, Remove); volume shows only when not 100% |
| 6.17 | **Tooltips:** an info tooltip leaves an empty grey bar across its row | Done: the tip box tells Slint its real size, so no empty one-line box draws behind a long tip |
| 6.18 | **Settings in categories:** a few clear categories; clicking one shows only its settings on its own page, no endless scroll (like Windows' own Settings) | Done (0.68) |
| 6.19 | **The sidebar:** the Mic Guard switch leaves it (Home and Settings keep it) | Done: the switch left; Home and Settings keep it |
| 6.20 | **Home:** the Before you go live card is only as tall as what it holds, no empty space | Done: the check box is only as tall as its lines |
| 6.21 | **Phone cards on the Phones page:** one ⋯ per phone (Rename, Change icon, Identify, Remove); Opens on and Effects move to the phone's settings, and Effects says plainly what it is (Animations: Auto, Full, Light) | Done (0.68), but Change icon waits for 6.30's icon picker |
| 6.22 | **The top bar:** the logo and name move to the top of the sidebar; the bar holds the sidebar button, Find anything, the page's name, space, the OBS and phone chip, and the window buttons; tidier look | Done: the logo and name top the sidebar; the bar holds the fold button, Find anything, the page name, the OBS chip and the window buttons |
| 6.23 | **A Streaming page** in the sidebar when Streaming is on: after each stream, its important moments (scene changes, with times) as chapters to paste into the stream's description, one list for the horizontal stream and one for the vertical; never mic taps and small things | Done: Streaming in the sidebar while the module is on opens the stream record; every scene change and mark is a chapter; the vertical stream keeps its own scene changes and its own list; each list has Copy |
| 6.24 | **Home's header:** Panic and Go live leave it (Panic stays on the phone, the tray and Ctrl+Alt+P) ; the Your decks card leaves Home too (decks stay in the Deck page's tabs) | Done: Panic and Go live left Home (phone, tray, Ctrl+K and Ctrl+Alt+P keep them); Your decks left Home |
| 6.25 | **The phone's tool icons in Edit deck:** Preview, Plan, Focus and Levels join the tabs in Edit deck, each with its ⋯ to move or hide it on phones; Add a separator puts a short line anywhere in the row | Done: the tools are tabs in Edit deck (move, Hide on phones); Add a line after puts a line anywhere on the row; the phone draws the row in that order, decks at the end |
| 6.26 | **Profile:** ready-made pictures to pick (shapes and icons in your colour) beside your own photo; your picture and name at the bottom of the sidebar, opening Profile | Done |
| 6.27 | **Look:** square theme tiles like Windows 11 (sidebar, button and accent in each); System, AMOLED Black, Daylight (light), Graphite (dark); more accent colours and a colour picker | Done (0.68) |
| 6.28 | **Background glow:** a soft glow of the accent colour behind each page, for depth; a Background glow switch in Look (phone: 5.12) | Done (0.68) |
| 6.29 | **New deck templates in a grid:** cards with icon, name, one line and four key chips (+N more); the whole card picks it; name field and filter in one row | Done: cards in a grid by group, as many columns as fit; icon, name, one line, three key chips and +N more; the whole card picks it (Enter too); name and filter in one row |
| 6.30 | **Deck page tabs in two levels:** decks (Streaming, Gaming…) on top; the chosen deck's pages (Main, Horizontal, Vertical, Sounds…) underneath; each tab's ⋯ also gets Change icon (owner, 11 Dec) | Done |
| 6.31 | **Adding keys, end to end:** the add-key list, the library and the key editor made quicker and clearer | Done: the search and the group in one row, a count of what matches, each action with the icon its key gets, Look in all groups when nothing matches, and the list fills the panel |
| 6.32 | **Sounds while OBS is closed:** a sound tapped while OBS is closed must not play later by itself when OBS opens (bug) | Done: once a sound ends or is stopped, its OBS source forgets the file, so OBS has nothing to play when it opens |
| 6.33 | **Vertical scene keys show what is on air:** a vertical stream's scene key gets the same on-air mark as a horizontal one (bug) | Done: the phone and the Deck page light a vertical scene key from the vertical stream's own scene |
| 6.34 | **Panic, fully yours:** Panic's list takes any action a key can do, a vertical stream's scene change included | Done: Add a step in Settings › Panic; also the vertical scene, stopping the stream or recording, every mic muted, a clip, a chapter mark, a sound, the desk sign, a Streamlabs scene, a Voicemeeter mute and Wait; they run right after the quick hide; programs and shortcuts stay out |
| 6.35 | **Modules in first run and Settings, hidden everywhere when off** (owner, 11 Dec): Core and Safety always on; Streaming, Sounds, Gaming, Work and meetings, Editing, Everyday to pick in first run and switch in Settings › Your setup › Modules (finer switches inside); a module off hides its pages, settings, Home cards, the OBS chip, Add key actions and packs, templates, search results and the phone's tabs, tools and jobs, never deleting data; the website's new description, the modules grid and "Free during the beta"; the price direction in decisions.md. The home page also gets the real sideways phone picture (from phone-shots) beside the PC's Deck page, with a row of counts read from the code at build time (modules, key actions, icons, deck templates; a test keeps them true). Steps, one ship each: **A** the module model and moving old settings across (pc/core, tested; never hides more than before; a switch hides, never cuts the OBS link; Mic Guard keeps its own switch under Safety); **B** Settings › Your setup › Modules; **C** first run's module cards (and an Editing template); **D** hiding on the PC (sidebar, Home, OBS chip, Add key, templates, Ctrl+K; keys say "Module off" with a fix); **E** the phone follows (tabs, tools, jobs); **F** the website and docs | Done (A to F) |
| 6.36 | **Try it here, a real demo** (owner, 11 Dec): the website's pretend deck looks and behaves like the phone app on its side (icons over names, the dock, dots for state), with a pretend stream beside it that reacts | Done |
| 6.37 | **One AMOLED look everywhere** (owner, 11 Dec): the website (and every page of it) in the PC app's AMOLED Black with the orange accent, as the phone already is | Done |
| 6.38 | **PC sideways preview: dock on the right** (owner, 11 Dec), as the phone draws it | Done |
| 6.39 | **Faster and lighter** (owner, 11 Dec): the PC app wakes only when something changes and redraws only what changed, measured before and after with `cargo run --release -p deck-app --example perf` | Done: the 50 ms redraw timer is gone (the window wakes only on a change), and the stream figures and mic level redraw only themselves. On this Linux computer, live with a phone, 20 s: a frame after a figure update 14.3 → 3.8 ms, an average frame 4.3 → 1.7 ms, CPU 1.53% → 1.10% of one core (the laptop figure is 8.5) |
| 6.40 | **More ready-made decks** (owner, 11 Dec) in the New deck gallery | Done: 9 more (19 in all) and a Streaming group: OBS Studio Mode, Stream figures, Vertical stream, Streamlabs Desktop, Key Light; Zoom, Google Meet, Slack under Office; Windows (snap, desktops, screenshots) under Everyday |
| 6.41 | **Folded sidebar: the profile tile without extra space** (owner, 11 Dec, bug): folded, the tile at the bottom is wider than the icon in it | Done: folded, the tile is a 44 px square with the picture in its middle, like the items above it |
| 6.42 | **PC phone preview: Panic's height** (owner, 11 Dec, bug): in the sideways preview's dock, Panic stretches to fill the rail instead of a key's height | Done: each button in the sideways preview's dock is a key's size, Panic included; the rail is only as tall as its buttons |
| 6.43 | **Phone: Sounds and Chat tabs like the deck pages** (owner, 11 Dec): sound keys look the same as scene keys (same size, shape and type), and swiping left and right moves between every tab, Sounds and Chat included, not only Main and Vertical | Done: sound keys are the same square, face and bold name as scene keys, with a green dot while playing; a swipe moves through every tab of the row, Sounds and Chat included, with the dots under the keys for all of them |
| 6.44 | **Phone: the Settings sheet's header and tabs** (owner, 11 Dec): the sheet's top (the empty band above the handle and the title) and its tab chips (Look, Dock, Screen, While live; the tally and desk sign chips) look poor; redo them as one dark pill-shaped track holding the tabs: the chosen tab a raised, lighter pill (an icon and a soft accent glow or a small dot under its name), the others dim text with icons, no box around each (the owner's tab samples, 11 Dec) | Done: no empty band above the handle (the sheet makes room for the phone's bars only below and beside); Settings' tabs, the tally light and the desk sign are one pill track, the chosen one a raised pill with an accent dot |
| 6.45 | **PC: dragging a sound key doesn't play it** (owner, 11 Dec, bug): on the PC, dragging and dropping a sound key to move it plays the sound; a drag must only move it | Done: Slint calls a pad's click before its release, so a drop on the pad it started from counted as a tap; a pad or key still being dragged never plays or runs |
| 6.46 | **Streaming page: every scene change as a list** (owner, 11 Dec): the stream's scene changes are kept by themselves, each with its time, and shown as a list to copy into the stream's description, so nothing is missed when the owner forgets to tap Mark | Done: under Chapters, Every scene change lists each change with its time, none left out for being short, with its own Copy (and one for the vertical stream) |
| 6.47 | **The phone can't find the PC: say why** (owner's case study, 11 Dec; [case-study.md](case-study.md) finding 1) | Done: the pairing panel asks Windows whether this Wi-Fi is Public (which hides the PC from phones) and says how to make it Private; Phone can't find this PC? opens the four causes in order |
| 6.48 | **Readable while live** (case study finding 8): no name on a phone key under 12 sp, the mini deck's words at 12 px | Done |
| 6.49 | **Now playing key** (the apps' selling points, 11 Dec; [case-study.md](case-study.md)): the song and artist playing on the PC on a key, from Windows' own media controls (Spotify, a browser, any player that tells Windows); a press plays or pauses | Done: a new key (This laptop › Now playing); the PC reads the song every 3 s only while a deck has the key; on the PC and the phone alike |
| 6.50 | **A slider key** (Touch Portal's selling point): drag on a key to set a volume (OBS source, a program, VoiceMeeter), not only tap up and down | Done: OBS › Volume slider; the key shows its sound's volume or Muted, as OBS confirmed; on the phone a tap opens its dial with − and + and Mute (a drag alone would fail WCAG 2.5.7, so the buttons stay); a press on the PC mutes or unmutes, like a dial pressed on Elgato's Stream Deck+. Programs and VoiceMeeter keep their up and down keys |
| 6.51 | **Your own words on a key** (Companion's variables): a key that shows words another key or a routine sets ("Round 3", "Guest: Riya") | Done: Timers and counters › Words on a key shows the words named (Guest, Round); Set words, as a key, a step or in a routine, puts words on every key of that name, with {time} and {date}; kept until the app closes, like counters |
| 6.52 | **A web request key** (Touch Portal, Companion): a key that calls a web address on your own network (a smart light, a home server); made on the PC only, never from a phone | Done: This laptop › Web request: GET, or POST with the data; only http:// addresses at home (192.168.x, 10.x, 172.16 to 31, localhost, .local), and a name that turns out to point outside is refused too; a 3 s wait; made on the PC only. https waits until a device needs it |
| 6.53 | **PC: a thicker slider** (owner, 12 Dec): the volume and setting sliders had a thin 4 px track | Done: an 8 px track and a 22 px knob on every PC slider |
| 6.54 | **Phone: Settings tabs that look like tabs** (owner, 12 Dec): the pill row read as a multiple choice question | Done: Material 3 primary tabs: an icon over each name, the open tab in the accent colour with a bar under it, a line under the row; pills stay only for real choices (tally light, desk sign) |
| 6.55 | **Phone: folder tabs in Settings** (owner, 12 Dec, with a picture): the open tab a raised card joined to the page under it, with a bar under its name; the others on a darker strip | Done (not pushed: the owner sends a batch first) |
| 6.56 | **Round stat rings** (owner, 12 Dec, with a picture of a health widget): live figures as coloured rings around a big number, like activity rings: the stream's health (bitrate, dropped frames, CPU) on Home and the phone | Done on the PC (not pushed): Home while live is one health card, like the owner's picture: Live · the time as its title; the figures each with an icon in its colour (frames sent, frames drawn, OBS's CPU, sending, Mic Guard); on the right three rings (from OBS every 2 s), each with its number in a bubble at the end of its arc, round the frames sent in a bright circle. The phone keeps its keys |
| 6.57 | **Phone on its side: the page dots cut the keys** (owner, 12 Dec): the dots and the page name above them took a band at the bottom, so the second row of keys was cut off | Done (not pushed): on its side no dots (the tabs on the top line show the page); upright, the page name floats over the keys for a moment instead of keeping a band empty |
| 6.58 | **Phone: pages and dots that loop** (owner, 12 Dec): with many pages, swiping should loop round, and the dots too | Done (not pushed): a swipe past the last page goes to the first and back from the first to the last; with more than 7 pages, 7 dots show round this page, looping, the end ones smaller to say there are more |
| 6.59 | **Bulk edit everywhere** (owner, 12 Dec): pick several things on a page at once (Select, Ctrl+click, Shift+click) and change them together from a bar at the bottom, with Undo instead of "Are you sure?". [Details](plan-12-dec.md#659-bulk-edit) | To do |
| 6.60 | **Drag and drop everywhere, with a landing box** (owner, 12 Dec): while a key is held, a dashed box shows where it will land and the other keys move aside; then the same for sound pads, routine steps, page tabs, folders, the bar's pins and a key's steps, and files dropped on the page. Every drag also has a way without dragging. [Details](plan-12-dec.md#660-drag-and-drop-with-a-landing-box) | To do |
| 6.61 | **The phone's bar (dock) beside Panic: add keys there, per page or the same everywhere** (owner, 12 Dec): pins become links to keys instead of copies, "+ Add" on the bar, and a choice: the same bar on every page, or its own on each page. Mic, Undo and Panic never change. [Details](plan-12-dec.md#661-the-phones-bar-keys-straight-onto-it-per-page-or-the-same) | To do |
| 6.62 | **Panic in the side editor, easy to follow** (owner, 12 Dec): Panic opens in the side editor as a numbered list in two groups, "At once (Undo puts these back)" and "Then, one by one", the way it really runs; "+ Add a step" uses the 6.70 picker with real scene and source lists. [Details](plan-12-dec.md#662-panic-in-the-side-editor) | To do |
| 6.63 | **Every side editor in three parts: header, content, footer** (owner, 12 Dec): one drawer for every side editor, `SidePanel` in parts.slint. Its header stays put (← Back while picking what a key does, a small line saying what it is, the name, ×); the content scrolls; the footer stays put. The key panel's footer: Remove (it asks in the footer), "Not saved yet", Cancel and Save. Save saves the whole deck and keeps Edit deck open with the panel closed; Cancel puts back everything changed since the panel opened on the key (a new key goes) and closes it; × and Esc keep the changes in the draft; Ctrl+S saves; the name box takes the keyboard. Panic's panel uses the same drawer with All settings and Done. Both 420 px or 42% of the window. [Details](plan-12-dec.md#663-side-editors-header-content-footer) | Done (12 Dec) |
| 6.64 | **"Comes up by itself" out of the way** (owner, 12 Dec): the card leaves Edit deck and moves to the deck tab's ⋯ menu, opening in the side editor; the tab shows a small icon while it's on. [Details](plan-12-dec.md#664-comes-up-by-itself-out-of-the-way) | To do |
| 6.65 | **Better forms, and a stepper where a form has steps** (owner, 12 Dec): each box with its label above and one hint or error line under it, lists instead of typing, Show on passwords, Test buttons, and a step track (Step 2 of 4) on forms with steps. [Details](plan-12-dec.md#665-better-forms-and-a-stepper) | Done (12 Dec): a `StepTrack` part (first run uses it); a key's box says what is wrong right under it (⚠ and the words, the box outlined) instead of at the top of the page; Show and Hide on every password and token box. Left for later: Test buttons beyond Look for OBS, steppers for New deck, OBS and chat, and the phone's forms |
| 6.66 | **A help button on every page and module** (owner, 12 Dec): a ? in each page's title row and each side editor (and F1) opens Help in the side editor; ⓘ marks on hard settings open on click, not only on hover. On the phone: the Settings sheet and the tabs; the deck itself gets none. [Details](plan-12-dec.md#666-a-help-button-on-every-page) | To do |
| 6.67 | **Deck page: Live now in one slim line** (owner, 12 Dec): the four tiles become one line about 36 px tall (On air time, dropped, sending speed, Mic Guard) that turns amber with a word when a figure needs a look; clicking it opens Home. [Details](plan-12-dec.md#667-live-now-in-one-slim-line) | To do |
| 6.68 | **Live means any stream: horizontal, vertical or several at once** (owner, 12 Dec): "any stream is live" (On air, Mic Guard, marks, the recap) apart from "this stream is live" (a scene key's On air mark), figures for each stream, Panic hides every live stream, and Routines and the recap count any stream. The stand-in OBS learns OBS's outputs and the Aitum plugins first. [Details](plan-12-dec.md#668-live-means-any-stream) | To do |
| 6.69 | **More streaming apps, and the safety parts for all of them** (owner, 12 Dec): one shape for every streaming app; Meld Studio next (a local WebSocket after all), PRISM through its obs-websocket if it has one, XSplit and TikTok LIVE Studio by shortcut keys only, Wirecast later; Settings shows what each app supports. [Details](plan-12-dec.md#669-more-streaming-apps) | To do |
| 6.70 | **Picking what a key does, in order; its steps kept tidy** (owner, 12 Dec): the picker in steps (type, then action, then its details) with search and Recent; a key's steps as numbered cards, with a tab for each of Tapped, Long pressed, Tapped twice and On Shift. [Details](plan-12-dec.md#670-picking-what-a-key-does-its-steps-as-cards) | To do |
| 6.71 | **Fewer steps for everything, and ready-made templates for every part** (owner, 12 Dec): count the clicks of 10 everyday tasks first, then cut them: keys made from OBS's scenes, keys named from what they do, copy and paste, rename in place, Undo instead of "Are you sure?", and one-tap templates. [Details](plan-12-dec.md#671-fewer-steps-and-templates-for-everything) | To do |
| 6.72 | **The fresh orange everywhere** (owner, 12 Dec: the buttons had the fresh orange, the theme still the old one): Orange's accent becomes the fresh orange of its buttons, `#F7931E` (was `#BF4A0B`), with its light and dark tones, selected fills and edges, and links and focus rings `#FFB870`; on the PC, the phone and the website. Marks and words on a solid accent (ticked boxes, a switch's knob, a chosen chip) turn near-black where white wouldn't read 4.5 to 1 (`on_accent` in core looks.rs, `Theme.on-accent`, `Midnight.onAccent`, the website's `--accent-text`). The other nine accents are unchanged until the owner gives their fresh colours | Done (12 Dec) |

## Phase 7: features

| # | Item | Status |
| --- | --- | --- |
| 7.1 | Drag and drop for keys, sounds and routines | Done (0.67.0), on the PC: keys in Edit deck, sound pads, a routine's steps; each also moves without a drag (‹ ›, ↑ ↓). Phones get the new order with the deck, as before |
| 7.2 | App keys show the app's own logo: the PC reads the program's icon and sends it to the phone; the name stays for screen readers | Done (0.67.0): on the phone an app key with its program's icon shows the logo alone, bigger (Show words brings the name back; screen readers always read it); app keys made before pictures get their program's icon once, at start |
| 7.3 | The Gaming deck, and about 150 icons in 9 groups | Done (0.67.0): the Gaming deck came with 9.2; 71 new icons (150 in all) in 9 groups: Stream, Sound, Apps, Layout, Work, Media, Gaming, Everyday, Symbols. The key editor picks the group from a drop-down; editing apps' play keys use the play icon |

## Phase 9: a control deck for everything, not only OBS

The owner (10 Dec): it is a control app for work, editing, streaming, gaming and fun; OBS is one app among many and streaming is one use among many. Every key type, macros, good templates, and many apps, as people use them all over the world.

| # | Item | Status |
| --- | --- | --- |
| 9.1 | **Research:** what the leading control decks offer and how people use them (Elgato Stream Deck and its plugin store, Touch Portal, Logitech's MX Creative Console and Loupedeck, Razer's Stream Controller, Macro Deck, Deckboard, Bitfocus Companion), compared with our feature map; the gaps, in order of how many people need them | Done: [control-decks.md](design/control-decks.md) |
| 9.2 | **OBS stops being first:** first run asks what the deck is for (work, editing, streaming, gaming, everyday, presenting) and needs no OBS; Home and the Deck page show OBS's live numbers only on a streaming deck; the product's words in `product.md` and CLAUDE.md say "control deck" first | Done: the first run asks what the deck is for (Work, Editing, Streaming, Gaming, Everyday, Presenting) and needs OBS only for Streaming; starting decks put yours first, with new Gaming and Everyday decks; OBS's live numbers show only on a deck with OBS keys; `product.md` and CLAUDE.md now lead with the control deck for everything |
| 9.3 | **Templates:** a gallery of ready decks with a preview and one-tap add: editing apps (Premiere Pro, DaVinci Resolve, CapCut, Photoshop), office (Excel, Word, PowerPoint, Teams), gaming (Discord, clips), everyday (media, volume), each in the deck file format so adding one needs no new code | Done (0.67.0): New deck shows the starting decks, then 10 ready decks under Editing apps (Premiere Pro, DaVinci Resolve, CapCut, Photoshop, Audacity), Office (Excel and Word, PowerPoint, Teams), Gaming (Discord and clips) and Everyday (Music), each with its keys as a preview and Use. Each is a deck file in `pc/app/gallery/`: a new one is a new file |
| 9.4 | **Macros:** keys that run steps built in the editor: key presses (down, up, together), text, waits, repeat, and conditions on what's open. No recorder: the app never watches the keyboard (CLAUDE.md) | Done: Hold keys down, Let keys go (held keys always let go at the end), Repeat the steps above (2 to 20), Only if a program is in front or open |
| 9.5 | **More key types:** timer and counter on the key, tap and hold, multi-state keys, per-app volume and the sound output device, window actions, text snippets with the date | Done. New: Counter, Stopwatch and Countdown keys (counted on the key, long press resets), App volume up, down and mute (Windows' mixer, one program), Choose sound output (Windows 11's own list), Shrink window, Hide all windows, Close the window (hold). Already there: tap and hold (long press, two taps, Shift, and hold-to-use keys), two-way keys, snap and full-size windows, {date}, {time} and {day} in snippets. Not built: keys with three or more states, and setting the output device directly (Windows has no public way) |
| 9.6 | **Other streaming apps** beside OBS (Streamlabs Desktop, Meld Studio, vMix), each only where it has a local control API, tested against a stand-in like FakeObs | Done: vMix (any function from its list, through its web API) and Streamlabs Desktop (scene, stream, recording, replay, through its remote control with its token), set up in Settings › Other streaming apps. Meld Studio: no public local API found, so none (12 Dec research found one: plan 6.69). Built on the shape 9.7 uses (`pc/apps`). Untested with the real apps |
| 9.7 | **Apps on this PC or home network, with no account:** VoiceMeeter, Elgato and Philips Hue lights, Home Assistant, Spotify through media keys; an integration shape so each is one small part | Done: VoiceMeeter (mute, louder, quieter on any input or output, through its own Remote API), the Elgato light (on/off, brighter, dimmer), Home Assistant (any service on one thing, with its token; made on the PC only), all on the shape 9.6 built (`pc/apps`, Settings › Other apps). Spotify: the music keys already do it. Philips Hue: not yet, its pairing needs the bridge's button and its current API is HTTPS only. Untested with the real apps |

## Phase 8: release and try

| # | Item | Status |
| --- | --- | --- |
| 8.1 | `develop` into `main` once GitHub's billing lets checks run (0.67.0 is waiting in that pull request) | Done: the repository went public, the checks ran free and 0.67.0 reached `main` on 11 December |
| 8.2 | The owner tries it on the laptop and phone (`docs/try-the-app.md`); fixes go in first | Waits: owner |
| 8.4 | Two design screens need a look on real hardware: small phones (module 59) on the Asus, and the panel inside OBS at 220 px wide (module 78) | Waits: owner |
| 8.5 | Measured on the laptop and the Asus: CPU and memory while streaming, tap to OBS, Panic to hidden (`spikes/RESULTS.md`) | Waits: owner |
| 8.3 | After each release, on real hardware: motion is smooth; under 2% CPU while switching pages during a test stream; no stutter on the Asus; everything works with Reduce motion and Effects › Light. Results in `spikes/RESULTS.md` | Each release |

## Later: not now, but not forgotten

Kept here so nobody spends credits on them yet. Each comes back as a numbered item when the owner says so.

| # | Item | Why it waits |
| --- | --- | --- |
| L.1 | Hindi for new words, and a Hindi speaker's check of the existing ones. The phone keeps today's Hindi; a word without a translation shows in English, so new screens ship in English only | Owner, 10 Dec: not important now |
| L.2 | Apps for Linux, iPhone and Mac | Owner, 10 Dec: after a major release; the owner and testers use Windows |
| L.3 | Pricing, Pro, accounts, licence keys, payments, store accounts, the name search | Owner, 20 Nov: after the free app is used and tested |
| L.4 | Public source or closed, and the other open decisions at the top of `decisions.md` | On hold until there is a working product |
| L.5 | An OBS plugin | Not planned for the first release (CLAUDE.md) |

The motion and UX details behind phases 4 to 7 are in [the UX study](design/ux-study.md).

## Inbox

The owner's wishes, oldest first, and the item each became.

| Date | Wish | Item |
| --- | --- | --- |
| 6 Dec | The phone deck in five bands, new keys, more icons, the page chip, a Gaming deck, the Bar with Panic's pencil, drag and drop | 5.1, 4.4, 7.3, 6.1, 6.2, 7.1 |
| 10 Dec | Remove the Python checks | 1.3 |
| 10 Dec | Research the standard first, do the work fully and check it; top-level design; fix the flaws in the apps and website | How every item is done; phase 3 |
| 10 Dec | Save credits, plan better, improve the setup | 1.1, 1.4, 1.5, 1.6 |
| 10 Dec | Remove old code and old-stack leftovers, step by step | Phase 2 |
| 10 Dec | A wish during work goes on the list; finish what's in hand | How every item is done |
| 10 Dec | Landscape on the phone is hardly usable: one row of keys, half visible | 5.2 |
| 10 Dec | A minimal look and setup | 4.3 |
| 10 Dec | A key that opens an app shows only the app's logo | 7.2 |
| 10 Dec | Scene keys: just the name, centred; on air as an indicator; indicators and icons instead of full text | 4.4 |
| 10 Dec | AMOLED black as the default look, beside the dark ones | 4.1 |
| 10 Dec | Keys like a minimal icon pack, and a choice of key background | 4.4, 4.5 |
| 10 Dec | Both apps look old: modern at every size and rotation, every kind of phone, tablet and PC window | 4.2 |
| 10 Dec | Merge our top bar with the Windows title bar; full screen on the phone, for more room | 6.6, 5.4 |
| 10 Dec | Focus on Windows (the owner and testers use it), the phone and the website; other platforms after a major release; the website updates only with major releases | Where work goes on GitHub |
| 10 Dec | Hindi isn't important now; keep a list of everything we'll do later, and focus on development, credits, quality and quantity | L.1 to L.5 |
| 10 Dec | Make repeated work quicker, to save credits | 1.7 |
| 10 Dec | The bar's buttons have random sizes; proper icons; minimal by default: words off, show things with icons, indicators and colour | 4.3, 4.4 |
| 10 Dec | The overall look and feel isn't good yet: study how it should look and improve it | Phase 4 (4.3 to 4.6) |
| 10 Dec | Do 2.4 and everything else one by one, without waiting | 2.4, 2.5, then the order of phases |
| 10 Dec | Theme, look and feel top class | Phase 4 |
| 10 Dec | Meaningful icons: the right icon for each thing | 4.4 (each action's own icon), 7.3 |
| 10 Dec | Stop switching to new wishes mid-step; Inbox row only | 1.2 (rule tightened in CLAUDE.md) |
| 10 Dec | Padding and margins: screens feel filled edge to edge | 4.7 |
| 10 Dec | Docks (side panels) for settings and changes; use the sidebar better | 6.7 |
| 10 Dec | Phone toasts pop up between taps: only when needed | 5.5 |
| 10 Dec | Proper icons for clip, go live and the rest; three keys a row; no words where they aren't needed | 5.6 (the icons themselves: 4.4, done on develop) |
| 10 Dec | A proper end to the PC sidebar | 6.3 |
| 10 Dec | Not an OBS app and not only streaming: control for work, editing, streaming, gaming and fun; all key types, macros, templates, many apps, as people use them worldwide | Phase 9 |
| 10 Dec | Tools, decks and pages in one scrollable, looping row on the phone; the same row on the PC, with hide and edit icons in Edit deck | 5.1, 6.1 |
| 10 Dec | One numbered plan, no repeats; work into `develop`, `main` only for large batches or when asked; better productivity | 1.4, Where work goes on GitHub |
| 10 Dec | The PC shows the keys in the phone's fixed columns and rows, in a phone preview, as other deck apps do | 6.8 |
| 10 Dec | Settings by module with big switches, showing only what is on; looks as picture boxes | 6.9 |
| 10 Dec | One top bar: fold button, search, on-air chip, then the window buttons; search and on air leave the sidebar | 6.6 |
| 10 Dec | Dialogs with a header, close ×, content and named buttons; tooltips and info buttons for major things; standard professional form controls; one design system (spacing, type, contrast AA/AAA, roundness) across both apps and the website; clean shared code (constants, enums, functions, components) | 4.8, 4.9, 4.10, 4.11, 2.6 |
| 10 Dec | A new logo in the style of a sample (a sweeping K and Z), and proper app icons for the PC and phone apps | 4.12 |
| 10 Dec | Look like the sample: Light, Dark, Auto cards; accent colour dots; an A to A text size slider with steps at common sizes | 6.9 |
| 10 Dec | Text boxes, drop-downs, checkboxes, switches, steppers and the rest like the sample sheet | 4.10 |
| 10 Dec | Improve the phone's look and feel; white space in both apps; show the phone's layout on the PC; do the whole list without stopping | 5.7, 4.13, 6.8; the order below |
| 11 Dec | The phone preview on the PC: tabs or a turn button, not paragraphs | 6.8 (done) |
| 11 Dec | Sound keys on the phone: name in the middle, centred | 4.4 (done) |
| 11 Dec | "Do all things": every item not waiting on the owner's hardware or GitHub billing | 3.3 to 3.6, 5.3 |
| 11 Dec | More in settings and docks (left, right, bottom) in both apps: find what to improve and do it | 6.10, 5.8, 5.9, 6.11 (all done) |
| 11 Dec | The repository is public: remove every piece of personal information, use dummy names | Done: the owner's name in examples is now Riya; the decision is in decisions.md |
| 11 Dec | Deck page: remove Work now (the deck on the phones, phones connected); fold Comes up by itself in Edit deck to one line, it takes room above the keys | 6.12 (done) |
| 11 Dec | Edit deck's tab bar: the pencil always there, rename in place, or one options button with Edit, Change icon, Remove; improve the whole bar | 6.13 |
| 11 Dec | The Deck page's What happened log: not on the Deck page, on its own page | 6.14 |
| 11 Dec | The phone picture on the PC: names break mid-word and the ring covers them | 6.15 |
| 11 Dec | Sounds: Show as as a view button, Play both and Quieter music in a menu, a proper word for Stop, a volume slider with its buttons | 6.16 |
| 11 Dec | Sounds: an edit button on each pad; no 100% on every pad | 6.16 |
| 11 Dec | A tooltip shows an empty grey bar | 6.17 |
| 11 Dec | Settings too long: categories, one shown at a time, no endless scroll | 6.18 |
| 11 Dec | Remove the Mic Guard switch from the sidebar | 6.19 |
| 11 Dec | Home: empty space in the Waiting for OBS card | 6.20 |
| 11 Dec | Phones page: Opens on and Effects in a menu, more editing (icon, name), say what Effects is | 6.21 |
| 11 Dec | Top bar: logo and name in the sidebar; then sidebar button, search, page name, space, OBS chip, window buttons | 6.22 |
| 11 Dec | A Streaming page: a stream's scene changes as chapters for the description, horizontal and vertical apart, no mic taps | 6.23 |
| 11 Dec | Home: Panic and Go live buttons not wanted there | 6.24 |
| 11 Dec | The phone's tool icons can't be edited: put them in the page editing menu; let people add separators in that row | 6.25 |
| 11 Dec | Phone: swipe left and right to change page, with page dots; nobody taps page names every time | 5.10 |
| 11 Dec | Phone: sound names can't be read | 5.11 |
| 11 Dec | Home: Your decks card not needed | 6.24 |
| 11 Dec | Profile: ready-made picture shapes, and the profile in the sidebar | 6.26 |
| 11 Dec | Remove GitHub's Linux checks for the PC app; they can come back later | Done: removed from `apps.yml` |
| 11 Dec | Every icon on the website and in both apps rounded, no sharp corners; screenshots of both apps | 4.14 (done) |
| 11 Dec | Look: Windows-style square theme tiles, named themes, more accent colours and a picker | 6.27 |
| 11 Dec | A background glow for depth, in both apps | 6.28, 5.12 |
| 11 Dec | New deck templates as a proper grid | 6.29 |
| 11 Dec | Streaming and Gaming as the main tabs, with their pages underneath | 6.30 |
| 11 Dec | Improve adding keys overall | 6.31 |
| 11 Dec | Phone: settings open from your picture or the logo, in tabs; no settings button on top | 5.13 |
| 11 Dec | A sound tapped while OBS is closed plays later by itself | 6.32 |
| 11 Dec | Both apps feel old, like a 90s app; they should feel new and fresh | 4.15 |
| 11 Dec | Arranging pages is a PC job, not on the phone | 5.13 |
| 11 Dec | The on-air mark works for horizontal scenes, not vertical ones | 6.33 |
| 11 Dec | Panic fully customisable as in the old app, a vertical scene change included | 6.34 |
| 11 Dec | Samples of the look wanted (Findexa, Elementor, SearchAtlas, pill tab bars, settings panels) | 4.15 |
| 11 Dec | The logo like a streaming badge: a blocky KZ; then orange and black, more pixelated | 4.12 |
| 11 Dec | Orange as the apps' default colour, the warm amber of the owner's picture; a bolder KZ in a new letter shape | 4.15, 4.12 |
| 11 Dec | The phone's four tool icons (Preview, Plan, Focus, Levels) at the end of the page bar, pages first | 6.25 |
| 11 Dec | Phone on its side: 6 columns of square keys; vertical keys added with no icon and named "V: …" | 5.2, 6.31 |
| 11 Dec | Remove the Mic card from the Deck page | 6.20 |
| 11 Dec | Normal view beside Upright and Sideways; the preview scrolls; a fresher orange | 6.30, 4.15 |
| 11 Dec | Modules across the apps and the website, the new description, the price direction | 6.35 |
| 11 Dec | The website's home page: the sideways phone picture and a row of counts read from the code | 6.35 |
| 11 Dec | Counts as 180+ with rolling numbers (no icons count); a centred hero with depth as it scrolls; Try it here as a phone on its side with Panic on the right | 6.35 (done) |
| 11 Dec | Try it here as a real demo: it should feel like the app | 6.36 |
| 11 Dec | Every app and the website in the AMOLED look of the PC app | 6.37 |
| 11 Dec | The PC's sideways phone preview: the dock with Panic on the right | 6.38 |
| 11 Dec | Home: Ready to go live and What happened in one column, beside Mic and Phones | 6.20 |
| 11 Dec | Looks: AMOLED, Light and Dark only; the fold icon in the top bar is too small | 6.27, 6.19 |
| 11 Dec | Use this logo (the white and orange KZ) | 4.16 |
| 11 Dec | Make the code faster and lighter; more ready-made decks | 6.39, 6.40 |
| 11 Dec | Folded sidebar: the profile tile has extra space | 6.41 |
| 11 Dec | On the PC, the Panic button's height (the phone preview's dock) | 6.42 |
| 11 Dec | Phone: sound keys look different from scene keys; swiping works only between Main and Vertical, not Sounds and Chat | 6.43 |
| 11 Dec | Phone Settings sheet: the header has an issue and the tabs don't look good; a picture of tabs the owner likes to follow | 6.44 |
| 11 Dec | On the PC, dragging and dropping a sound plays it | 6.45 |
| 11 Dec | Streaming page: the scene change history, as a list, for the stream description (marks get forgotten) | 6.46 |
| 11 Dec | Study apps like ours, find the real problems, fix ours; easy to understand and read | [case-study.md](case-study.md); 6.47, 6.48 |
| 11 Dec | Their looks, style guides and main selling points: why people use them; bring what fits into ours | [case-study.md](case-study.md); 6.49 (done), 6.50, 6.51 |
| 12 Dec | Build what's required of the missing features; release the current app to test | 0.70.0; 6.50, 6.51, 6.52 |
| 12 Dec | Make the slider's bar thick | 6.53 |
| 12 Dec | Settings tabs look like a multiple choice question, not tabs | 6.54 |
| 12 Dec | Folder-style tabs, like the picture | 6.55 |
| 12 Dec | Round stat rings, like a health widget | 6.56 |
| 12 Dec | The page dots take room on top, so keys drop off | 6.57 |
| 12 Dec | Loop the pages and their dots, for many pages | 6.58 |
| 12 Dec | Bulk edit option across the whole system | 6.59 |
| 12 Dec | Drag and drop with an outline box where the key lands; drag in more places | 6.60 |
| 12 Dec | Add keys straight onto the bar beside Panic; let the bar change with the page, or stay the same for all | 6.61 |
| 12 Dec | Change what Panic does in the side editor, so it's easy to understand | 6.62 |
| 12 Dec | The side editor needs a header, content and footer, with Save in it, not × and Done together on top | 6.63 |
| 12 Dec | "Comes up by itself" takes too much room even folded; put it in a menu or another way | 6.64 |
| 12 Dec | Upgrade forms; a stepper on forms with steps; a help button on pages and modules | 6.65, 6.66 |
| 12 Dec | Deck page: the Live now tiles take a full row; show them in less room | 6.67 |
| 12 Dec | Everything (Panic, scene changes, stats, safety) must work when live on the vertical stream alone, and with several streams; no blockers | 6.68 |
| 12 Dec | Support the other streaming apps like OBS, too | 6.69 |
| 12 Dec | Adding a key: pick the type first, then the action; keep a key's several steps neat | 6.70 |
| 12 Dec | Improve what exists so each thing takes fewer steps; ready templates for everything; quick setup | 6.71 |
| 12 Dec | The theme still uses the old orange: change it to the fresh orange; fresh colours for the theme | 6.72 |
