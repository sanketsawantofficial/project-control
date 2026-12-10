# Where we are

The short version, for the owner. Updated with every release.

## Progress

| | Done |
| --- | --- |
| 🧱 Building the free app (36 modules, 4 steps each; module 33 removed) | **100%** |
| 🦀 The rebuild: PC app in Rust, phone app in Kotlin, website in Astro (6 steps) | **100%**: all 6 steps done. The PC app (Home, Deck and its editor, Phones, Settings, Sounds, Windows keys, tray, installer, the panel inside OBS, first run), Mic Guard through OBS and through Windows, the phone app (pairing, deck, Panic and Undo, Mic Guard, the check, Levels, Look, Sounds, tally light, Twitch, YouTube and Kick chat, Hindi), the website with your Studio |
| 🎨 The final designs, built screen by screen (45 modules, 38 to 82) | **43 of 45 done** (about 98%). All 10 batches are built. The last two only need a look on your hardware with 0.63.0 or newer: small phones (59) on your Asus, and the panel inside OBS at 220 px wide (78). The features of the first Python app: **12 of 12** back (favourites in 0.64.0) |
| 🧪 Tried on the owner's laptop and phone | **Early**: the app ran, the phone connected |
| 💳 Accounts and payments | On hold by choice, after a free beta |

Version on the website: see the footer of the download page. Every update raises it.

## What's left

- **Everything still to do, numbered:** [plan.md](plan.md).
- **Smoother and easier:** the next steps, in order, are in [plan.md](plan.md) (motion, the new key, the phone deck's five bands, the page chip, drag and drop, calmer pages). Your new wishes go into its Inbox. Building starts after your week of testing.
- **Try it on your laptop and phone:** `docs/try-the-app.md`, about 30 minutes. Tell me what worked and what didn't.
- **Then:** every design screen is built. What's left is checking on your hardware: the phone on your Asus at its real size, the home screen widget, the mini deck over a game, and the panel inside OBS. GitHub's checks are waiting on its billing: once that's fixed, the release goes to the download site.

0.67.0: **The phone works on its side, and AMOLED Black.** On the phone, the top is one line: the deck's name opens your decks, **More** holds Preview, Plan, Focus and Levels, and on its side the tabs join that line, so two full rows of keys show instead of one cut-off row. The bar at the bottom is icons only, in fixed squares, with Panic filling the rest; Keys are minimal too: no outline, the icon over the name, scene keys show just the name, and a dot shows the state (red with a red frame on air, green for on, a ring for off). The PC app's Deck page draws keys the same way, and every action has an icon that says what it does (end stream, snap a window, selection tool, wait, break and 14 more). **Show words** in Look › This phone brings the words back. **AMOLED Black, the new default look.** A pure black background with soft grey cards and no glow: clean, and easy on OLED screens. Phones are black from the start, before pairing too; pick Midnight on the PC and phones follow it. On the PC, cards in AMOLED Black have no outline: they stand apart by a lighter grey. **Key style** in Settings › Look › Keys: Soft (a gentle fall of the key's colour, the default), Solid, or Outline; phones follow it. Midnight and the others stay in **Settings › Look**, and every look you pick is now kept after a restart (Daylight and Neon Coast weren't). **No OBS needed to start.** The first run asks what the deck is for (Work, Editing, Streaming, Gaming, Everyday, Presenting); OBS comes in only if you pick Streaming, and the starting decks put yours first, with new Gaming and Everyday decks. OBS's live numbers show on Home and the Deck page only when your deck has OBS keys. **Three keys across** on a phone held upright, and keys whose icon says it all (go live, record, clip, mic, undo…) show just the icon; **Show words** brings the names back. **One row** under the deck name: the tools as icons (Preview, Plan, Focus, Levels), then your pages, then your decks; More and the deck menu are gone. When the row is wider than the screen it loops round. **Fewer pop-ups:** a tap that worked shows on its key (its light, or Done for a moment), not in a note; notes (something failed, a timer) show in the top line for 4 seconds, so the keys never move. **Full screen:** the phone hides its clock and buttons while the deck is open; swipe from the edge to see them. Look › This phone › Full screen turns it off. **On the PC**, the Deck page has the same one row: pages, then decks. In Edit deck, an eye on Sounds and Chat hides them on phones, and a pencil on the page or deck you are on renames or removes it. Under the keys, **the phone's bar** shows as phones draw it: the mic, your pins, and Panic, whose pencil opens what Panic does. **Square keys** on the phone and the PC: on the phone three across upright and three rows on its side. The mic, your pins and Panic are equal squares in a small **dock** under the keys. Keys grow to fill the screen, upright and on its side. **Swipe sideways** to change page; dots under the keys show where you are. **The PC sidebar** ends properly: Settings and About sit together at the bottom with the version, and the fold button there shrinks the sidebar to its icons (kept after a restart). The status at the top is one line: on air or not, then OBS and the phone, each with a dot. **Calmer pages:** Settings has no Save buttons any more (a box saves when you leave it), and a **Jump to** list beside it (a menu on a small screen) takes you to any section. Home leaves out counts of nothing (no "0 clips") and shows Last stream only once a stream has ended. Buttons that wait for OBS say so: Looking…, Trying…, Fixing…. **A simpler first run:** three choices in sight per step (More and See all show the rest), Skip setup as a small link, and at most two buttons at the bottom: Back and the way on. **One top bar on the PC:** Windows' title bar is gone; the app's bar holds the sidebar button, Find anything, the on-air chip, then minimise, maximise and close, and still moves, snaps and resizes the window. If it misbehaves on your PC, Settings › The window › Use Windows' title bar brings Windows' bar back. **The sidebar** is calmer: the page you are on is a soft accent pill with its icon in the accent, Phones shows how many phones are online, and Home shows an amber dot when the check has something to see to (a dot on the icon when the sidebar is folded).

0.66.1: **Tidier behind the scenes.** The apps work as before; the project's own checks now need fewer tools. What's coming next is in [plan.md](plan.md).

0.66.0: **A new look and a style guide.** Two new looks in **Settings › Look**: **Daylight** (light, for bright rooms) and **Neon Coast** (dark teal with a sunset-pink accent, a special look of our own). Phones take a dark look's colours too. In **Edit deck**, picking a key opens its editor as a **panel from the right**; **Done** or Esc closes it. Buttons and keys change softly on hover (off with Reduce motion or Light effects). Corners and gaps are the same on the PC, the phone and the website. The **Slint notice** left the About screen: its badge now sits, small, at the bottom of the download page and on the licences page, which lists today's parts. The rules for all three are in `docs/design/system.md`.

0.65.0: **Sounds and Chat are tabs** beside your pages (Main, Vertical…), on the PC's Deck page and on the phone. In **Edit deck**, **‹ and ›** on each tab move it, and **Hide on phones** takes Sounds or Chat away for that deck. On the phone, the **sliders button** at the top right opens Look, pages and this phone as a sheet from the bottom, out of the keys' way; each phone can move or hide its own tabs there. The PC sidebar is grouped (**Stream**, **Set up**), shows the name, a **Find anything** box (Ctrl+K) and a bar beside the page open; it looks right in light themes too.

0.64.0: **Your favourites first**: after two weeks with a deck, the Deck page may ask to put the keys you press most at the front (only when you say so, never while live). The counts stay on this PC; **Settings › Privacy** turns them off or forgets them. Three colours were a little too faint and are fixed: the outline of switches, the dim words on the selected sidebar row, and a main button under the mouse. The phone's keys are now measured at five screen sizes, with 200% text and in Hindi.


Older releases: their notes are in Git history and in [decisions.md](decisions.md).

## Where to look

| What | Page in this Studio |
| --- | --- |
| Every module and its steps | Modules |
| What you asked for, and what was done | Handoff |
| Why things are the way they are | Decisions |
| The 7 stages | Roadmap |
