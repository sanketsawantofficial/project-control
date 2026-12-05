# Where we are

The short version, for the owner. Updated with every release.

## Progress

| | Done |
| --- | --- |
| 🧱 Building the free app (36 modules, 4 steps each; module 33 removed) | **100%** |
| 🦀 The rebuild: PC app in Rust, phone app in Kotlin, website in Astro (6 steps) | **100%**: all 6 steps done. The PC app (Home, Deck and its editor, Phones, Settings, Sounds, Windows keys, tray, installer, the panel inside OBS, first run), Mic Guard through OBS and through Windows, the phone app (pairing, deck, Panic and Undo, Mic Guard, the check, Levels, Look, Sounds, tally light, Twitch, YouTube and Kick chat, Hindi), the website with your Studio |
| 🎨 The final designs, built screen by screen (45 modules, 38 to 82) | **43 of 45 done** (about 98%). All 10 batches are built: [remaining.md](remaining.md). The last two only need a look on your hardware with 0.63.0 or newer: small phones (59) on your Asus, and the panel inside OBS at 220 px wide (78). The features of the first Python app: **12 of 12** back (favourites in 0.64.0) |
| 🧪 Tried on the owner's laptop and phone | **Early**: the app ran, the phone connected |
| 💳 Accounts and payments | On hold by choice, after a free beta |

Version on the website: see the footer of the download page. Every update raises it.

## What's left

- **Try it on your laptop and phone:** `docs/try-the-app.md`, about 30 minutes. Tell me what worked and what didn't.
- **Then:** every design screen is built. What's left is checking on your hardware: the phone on your Asus at its real size, the home screen widget, the mini deck over a game, and the panel inside OBS. GitHub's checks are waiting on its billing: once that's fixed, the release goes to the download site.

0.65.0: **Sounds and Chat are tabs** beside your pages (Main, Vertical…), on the PC's Deck page and on the phone. In **Edit deck**, **‹ and ›** on each tab move it, and **Hide on phones** takes Sounds or Chat away for that deck. On the phone, the **sliders button** at the top right opens Look, pages and this phone as a sheet from the bottom, out of the keys' way; each phone can move or hide its own tabs there. The PC sidebar is grouped (**Stream**, **Set up**), shows the name, a **Find anything** box (Ctrl+K) and a bar beside the page open; it looks right in light themes too.

0.64.0: **Your favourites first**: after two weeks with a deck, the Deck page may ask to put the keys you press most at the front (only when you say so, never while live). The counts stay on this PC; **Settings › Privacy** turns them off or forgets them. Three colours were a little too faint and are fixed: the outline of switches, the dim words on the selected sidebar row, and a main button under the mouse. The phone's keys are now measured at five screen sizes, with 200% text and in Hindi.

0.63.0: **The website**: **Try it here** (a pretend deck: tap scenes, mute, pretend to talk while muted and see Mic Guard), more common questions, today's phone pictures, **Did this help?** under every help page (sends only when you press it), and Privacy as a **What goes where** table. **After the stream**: **Make it a key** (a scene you put on air often, clips, marks) and **Next time**, a note the check shows before your next stream. **Ctrl+K** copies snippets with today's date filled in. The **mini deck** lets clicks through the gaps between its keys, and can be **See-through**. On the phone: a **home screen widget** (Save clip, Mute everywhere, Open; Not connected when it can't reach your PC), and Look › This phone: **Hold pop-ups while live**, **Scene pictures on Preview**, **Live levels**.

Older releases: their notes are in Git history and in [decisions.md](decisions.md).

## Where to look

| What | Page in this Studio |
| --- | --- |
| Every module and its steps | Modules |
| What you asked for, and what was done | Handoff |
| Why things are the way they are | Decisions |
| The 7 stages | Roadmap |
