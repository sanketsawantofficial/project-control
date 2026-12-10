# The plan, step by step

What we build next, in order. One step at a time: each step ends with every check run, new pictures, and a line here marked done. A few steps go to `main` together as one release for the owner to try.

The details of each fix are in [the UX study](design/ux-study.md). New wishes from the owner go into **Inbox** first, then get a place in the steps.

## How every step is done

1. **Research first.** Check how well-made tools handle the same thing, and the standard that covers it: WCAG 2.2 AA (contrast, focus, targets, reduced motion), Nielsen's 10 usability heuristics, Material 3 on the phone, Fluent 2 on the PC. Write the source in the step's notes.
2. **Build it whole:** every state (empty, loading, error, offline), every look, phone and PC.
3. **Walk the real flow** with screenshots, not only the screen that changed.
4. **Check:** `npm run check:changed` (one line per step), then new pictures if a screen changed.
5. **Mark it done here**, with the release it went out in.

New wishes that arrive during a step go into the Inbox; the step in hand is finished first.

## Clean-up first: old code and the old stack

Small steps, one at a time, each checked before the next.

| # | Step | Status |
| --- | --- | --- |
| C1 | **One command for every check** (`npm run check`, `npm run check:changed`): one line per step, the log only when a step fails | Done |
| C2 | **Leftovers of the first (Python) app in tools:** the Version check's fallback to `project_control/__init__.py`; the install guide's note | Done |
| C3 | **The installer's removal of the first app:** keep until the owner's laptop no longer has it, then remove from `installer/pc-setup.iss` and the release notes | Waits on the owner |
| C4 | **Old docs:** `architecture.md` describes the first app; `rebuild.md` and `remaining.md` are finished lists. Fold what still holds into `rebuild-architecture.md` and `status.md`, and remove the rest | To do |
| C5 | **`decisions.md` is over 1,000 lines:** keep the last month, move older entries to `docs/decisions-archive.md` so a session reads less | To do |
| C6 | **Unused files:** website styles and scripts no page uses, old wireframes in the Studio, pictures no doc shows; each checked with a search before it goes | To do |
| C7 | **Code comments that point at the first app's files** (18 in `pc/`): reword to say what the code does | To do |

## The website: flaws found (10 December 2026)

| # | Flaw | Standard | Status |
| --- | --- | --- | --- |
| W1 | **What's new** showed a placeholder ("appears once the site can read GitHub") whenever the build had no GitHub access, and pull request titles otherwise. Now it shows the last four release notes from `status.md`, in users' words | Nielsen 1 (status) and 2 (the user's language) | Done |
| W2 | Sections fade in on scroll: checked; they show without the script and with Reduce motion | WCAG 2.3.3 | Fine |
| W3 | The hero badge wraps awkwardly on a phone ("Works with OBS Studio, or / without") | Material 3 type, no orphans | To do |
| W4 | The home page is about 13,600 px tall on a phone: 11 sections. Well-made landing pages keep 5 to 7 and move the rest to Docs | Nielsen 8 (minimalist design) | To do |
| W5 | "A new name, so here is exactly what it does and doesn't do" reads awkwardly | Voice table in `brand.md` | To do |
| W6 | Walk the whole journey: website → download → Windows warning → install → first run → pair → first tap → OBS closed → phone lost, with a screenshot at each step | Nielsen 3, 5, 9 | To do |

## Steps

| # | Step | Where | Size | Status |
| --- | --- | --- | --- | --- |
| 1 | **Motion base:** curve and duration tokens on PC, phone and website; dialogs, the first-run wizard, toasts and the phone's sheet slide and fade in; Back closes the phone's sheet. On the PC, dialogs still close at once (Slint removes them in one frame) | PC, phone | Small | Done (on develop, next release) |
| 2 | **Page change motion** on both apps; the PC key dips when pressed | PC, phone | Small | To do |
| 3 | **The new minimal key** on PC and phone, the same design, with state pills; key names shrink before they wrap. **Scene keys** show only the scene name, centred, small semibold, no icon; **on air** is a red dot and a frame, not words (shape and colour, never colour alone; screen readers still hear "On air"). Short states become indicators or icons across both apps (owner, 10 Dec). A picture goes to the owner for a yes first **Key style** setting (owner, 10 Dec): soft gradient (rounded square, one colour fading lighter at the top, thin white line icon, like a minimal icon pack), solid, plain black, or outline only. | PC, phone | Medium | To do |
| 4 | **The phone deck's five bands:** header (picture, name, deck picker, settings), a looping tab strip, big keys, page dots with swipe, the footer bar; columns in landscape, so landscape shows at least two full rows of keys with nothing cut off (owner, 10 Dec). A picture to the owner first | Phone | Large | To do, first among the app steps |
| 5 | **The PC page chip** `‹ name ✎ 👁 ›`: rename, hide on phones and move in one place; the same for deck chips | PC | Small | To do |
| 6 | **The Bar section** on the PC's Deck page, with a pencil on Panic that opens its side panel | PC | Small | To do |
| 7 | **Drag and drop** for keys, sounds and routines | PC, phone | Medium | To do |
| 8 | **Calmer pages:** Settings saves by itself (no Save buttons) with a jump list of groups; Home hides zeros and shows Last stream only after a stream; buttons that wait say "Looking…" or "Saving…" | PC | Medium | To do |
| 9 | **A simpler first run:** three choices per step at most | PC | Medium | To do |
| 10 | **The Gaming deck** and about 150 icons in 9 groups | PC, phone | Medium | To do |
| 11 | **The inset sidebar** that folds to icons, and a one-line status | PC | Medium | To do |
| 12 | **Profile picture** in the phone header: needs a decision on size and where it is kept | PC, phone | Small | Needs a decision |
| 13 | **A minimal look:** fewer borders, boxes and colours; more space; one accent; quiet type. Research first (Fluent 2, Material 3, Linear, Things), a picture to the owner before it's built | PC, phone, website | Medium | To do |
| 14 | **App keys show the app's own logo:** the PC reads the icon from the program file and sends it to the phone as a small picture; the key shows the logo only, the name stays for screen readers. Research first (how Elgato and Loupedeck do it) | PC, phone | Medium | To do |
| 15 | **Every size and rotation, both apps:** research (Material 3 window size classes: compact under 600 dp, medium 600 to 840, expanded over 840; Fluent 2 breakpoints; how Elgato and Loupedeck apps, Discord, Spotify and Linear adapt), then a size table the deck follows: keys per row, bands or columns, text size. Test shots at 320×568, 360×800, 393×873, 412×915, 480×1000 (tall), landscape of each, a foldable (673×841) and a tablet (800×1280); the PC at 800×600 up to 3440×1440. A picture to the owner first | PC, phone | Large | To do, first among the app steps |

Steps 1 and 2 change no messages and go together. Steps 3 and 4 change the look most, so a picture goes to the owner before they're built everywhere.

## Inbox

The owner's new wishes, newest last. Each gets a number in **Steps** once it's understood.

| Date | Wish | Goes to step |
| --- | --- | --- |
| 10 Dec | Research the standard first, then do the work fully and check it end to end; top-level design and interaction; fix the flaws across the apps and website | How every step is done; W1 to W6; steps 1 to 12 |
| 10 Dec | Save credits; plan better; optimise the setup | C1, How every step is done, C5 |
| 10 Dec | Remove old code and old-stack leftovers, step by step | C2 to C7 |
| 10 Dec | A new wish during work goes on the list; finish what's in hand first | How every step is done |
| 10 Dec | The phone app in landscape is hardly usable: the top takes too much space, and only one row of keys shows, half cut off. Fix every rotation | Step 4 (the five bands become columns in landscape), done first among the app steps |
| 10 Dec | A minimal look and setup: fewer lines, boxes and colours; calm screens | Steps 3, 8, 9, 11, and a minimal default look (new step 13) |
| 10 Dec | A key that opens an app shows only that app's logo | New step 14 |
| 10 Dec | A scene key shows just the scene name, centred, small and semibold, no icon; on air is an indicator, not words. Show states with indicators and icons instead of full text | Step 3 |
| 10 Dec | AMOLED black as the default look, beside the dark ones (clean, like a car dashboard) | Done in 0.67.0 |
| 10 Dec | Keys like a minimal icon pack: soft rounded squares, a gentle gradient of one colour, a thin white line icon. Let users pick the key background (solid, soft gradient, plain black, outline) | Step 3, plus a key style setting |
| 10 Dec | Both apps look old: study how top brands and designers build apps like this, and make both modern at every size and rotation: small, normal, tall and wide phones, foldables, tablets, small and ultra-wide PC windows | New step 15, before steps 3 and 4 |

## Checked on real hardware after each release

1. Dialogs, the wizard, the Look sheet and the key panel open and close smoothly, never slowly.
2. During a test stream, the app stays under 2% CPU in Task Manager while switching pages.
3. On the Asus, switching tabs and opening the sheet while chat scrolls doesn't stutter.
4. With Reduce motion (PC) and Effects › Light (phone), everything works with no motion.

Results go in `spikes/RESULTS.md`.
