# The plan, step by step

What we build next, in order. One step at a time: each step ends with every check run, new pictures, and a line here marked done. A few steps go to `main` together as one release for the owner to try.

The details of each fix are in [the UX study](design/ux-study.md). New wishes from the owner go into **Inbox** first, then get a place in the steps.

## Steps

| # | Step | Where | Size | Status |
| --- | --- | --- | --- | --- |
| 1 | **Motion base:** curve and duration tokens on PC, phone and website; dialogs, the first-run wizard, toasts and the phone's sheet slide and fade in; Back closes the phone's sheet. On the PC, dialogs still close at once (Slint removes them in one frame) | PC, phone | Small | Done (on develop) |
| 2 | **Page change motion** on both apps; the PC key dips when pressed | PC, phone | Small | Next |
| 3 | **The new minimal key** on PC and phone, the same design, with state pills; key names shrink before they wrap and the state keeps its own line. A picture goes to the owner for a yes first | PC, phone | Medium | To do |
| 4 | **The phone deck's five bands:** header (picture, name, deck picker, settings), a looping tab strip, big keys, page dots with swipe, the footer bar; columns in landscape. A picture to the owner first | Phone | Large | To do |
| 5 | **The PC page chip** `‹ name ✎ 👁 ›`: rename, hide on phones and move in one place; the same for deck chips | PC | Small | To do |
| 6 | **The Bar section** on the PC's Deck page, with a pencil on Panic that opens its side panel | PC | Small | To do |
| 7 | **Drag and drop** for keys, sounds and routines | PC, phone | Medium | To do |
| 8 | **Calmer pages:** Settings saves by itself (no Save buttons) with a jump list of groups; Home hides zeros and shows Last stream only after a stream; buttons that wait say "Looking…" or "Saving…" | PC | Medium | To do |
| 9 | **A simpler first run:** three choices per step at most | PC | Medium | To do |
| 10 | **The Gaming deck** and about 150 icons in 9 groups | PC, phone | Medium | To do |
| 11 | **The inset sidebar** that folds to icons, and a one-line status | PC | Medium | To do |
| 12 | **Profile picture** in the phone header: needs a decision on size and where it is kept | PC, phone | Small | Needs a decision |

Steps 1 and 2 change no messages and go together. Steps 3 and 4 change the look most, so a picture goes to the owner before they're built everywhere.

## Inbox

The owner's new wishes, newest last. Each gets a number in **Steps** once it's understood.

| Date | Wish | Goes to step |
| --- | --- | --- |

## Checked on real hardware after each release

1. Dialogs, the wizard, the Look sheet and the key panel open and close smoothly, never slowly.
2. During a test stream, the app stays under 2% CPU in Task Manager while switching pages.
3. On the Asus, switching tabs and opening the sheet while chat scrolls doesn't stutter.
4. With Reduce motion (PC) and Effects › Light (phone), everything works with no motion.

Results go in `spikes/RESULTS.md`.
