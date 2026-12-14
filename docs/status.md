# Where we are

The short version, for the owner. Updated with every release.

## Progress

| | Done |
| --- | --- |
| 🧱 Building the free app (36 modules, 4 steps each; module 33 removed) | **100%** |
| 🦀 The rebuild: PC app in Rust, phone app in Kotlin, website in Astro (6 steps) | **100%**: all 6 steps done. The PC app (Home, Deck and its editor, Phones, Settings, Sounds, Windows keys, tray, installer, the panel inside OBS, first run), Mic Guard through OBS and through Windows, the phone app (pairing, deck, Panic and Undo, Mic Guard, the check, Levels, Look, Sounds, tally light, Twitch, YouTube and Kick chat, Hindi), the website |
| 🎨 The final designs, built screen by screen (45 modules, 38 to 82) | **43 of 45 done** (about 98%). All 10 batches are built. The last two only need a look on your hardware with 0.63.0 or newer: small phones (59) on your Asus, and the panel inside OBS at 220 px wide (78). The features of the first Python app: **12 of 12** back (favourites in 0.64.0) |
| 🧪 Tried on the owner's laptop and phone | **Early**: the app ran, the phone connected |
| 💳 Accounts and payments | On hold by choice, after a free beta |

Version on the website: see the footer of the download page. Every update raises it.

## What's left

- **Everything still to do, numbered:** [plan.md](plan.md).
- **Now: the production plan** ([production-plan.md](production-plan.md)), from 14 December: each area tested as a person would, fixed and lifted in turn. Step 1 is done: a clean Windows computer and an Android emulator on GitHub now install and use the apps as a person would (8.20), and that walk found and these fixes closed: **one copy at a time** (opening it again brings the first copy forward, 8.21); **Setup over a running app** closes and reopens it, with one start-with-Windows entry that uninstalling removes (8.22); **the first start fits small screens** (at 1024 × 768 the first steps' Next was off the screen).
- **Fixed 13 December (0.74.1): the Deck page and Sounds.** A click on a key runs it (its editor only in Edit deck); a dragged key no longer sticks half-way; drag a key down onto the phone's bar to pin it; a sound's new name no longer jumps back while you type.
- **Fixed 13 December (0.74.1): Kick and YouTube chat stayed on "Waiting for chat".** Kick changed its chat key; the phone now asks Kick for the current one. YouTube channel links like `youtube.com/channel/UC…` and channel ids are now read. Both tested on live channels.
- **Fixed 14 December (production plan steps 5 and 6): other apps and shortcut keys.** Home Assistant, vMix, Streamlabs and Elgato lights take an address as people type it (`http://192.168.1.20:8123/`, `homeassistant.local`) and only connect inside your home; a Streamlabs key says whether the stream or recording is starting or stopping; Start slideshow works in Google Slides too. A check now presses every one of the 185 actions once and checks each shortcut key (8.26, 6.103, 9.10, 9.11).
- **New 14 December: neat version numbers and a proper What's new.** Versions now follow the rule most software uses (Semantic Versioning): the next release is **1.0.0-beta.1**, fixes after it are beta.2, beta.3, and **1.0.0** is the day it is ready for everyone. Every version has a short list of what's new, improved and fixed in [changelog.md](changelog.md); the website's What's new and each GitHub release are made from it, grouped by version with its date. How it works: [versions.md](versions.md).
- **Removed 14 December: the hidden dashboard on the website** (your ask). The footer logo is a plain logo again, and nothing builds or updates the dashboard any more.
- **New 14 December: the deck in a web browser** (your pick, 9.19). A tablet, an iPhone or a second computer can be the deck without an app: on the PC, open **Phones › Add a phone › Use a web browser**, then scan its code or open the copied address in the other device's browser. The browser warns once that it doesn't know the PC's certificate: choose Advanced, then continue. It pairs like a phone, shows under Phones as "Browser on iPad" (or the device it is), and Remove takes it away. Only on your home Wi-Fi; nothing goes through the internet. Not tried on a real tablet yet.
- **New 14 December: values on keys** (your pick, 9.18). Under Timers and counters, **Add to a value** counts up (or down with -1) on every **Words on a key** with the same name, like Round 3. A new step, **Only if a value…**, lets the steps after it run only when a value is, is not, is more than or is less than something, like "only if Round is more than 2". Values last until the app closes.
- **New 14 December: Philips Hue lights** (your pick, 9.17). In Settings › Other apps, type the Hue Bridge's address, press the round button on the bridge, then **Pair**. Six keys switch a room (or every light): on/off, on, off, brighter, dimmer and a scene by its name in the Hue app. It talks to the bridge on your home network only, never through a Philips account. Not tried with a real bridge yet: it follows Philips' published local API.
- **New 14 December: GIFs on keys** (your pick, 9.16). In Edit deck, **Choose an icon** › **Your own picture…** now takes a GIF, and a moving one plays on the key in the PC window and on the phone. A long GIF keeps every second frame so it reaches the phone quickly.
- **Fixed 14 December: sounds on a new PC.** A sound whose file was deleted, or not copied over, now says so on the phone instead of claiming to play, and a damaged sound list is kept aside instead of being written over (8.28).
- **Fixed 14 December: a starting deck never begins with keys switched off.** On a clean Windows PC, picking Everyday as the use and as the first deck left Screenshot and File Explorer saying Module off, because they come from Work. Picking a starting deck now switches on what its keys need, and OBS too for the Streaming deck, so every key works from the first tap.
- **New 14 December: a shortcut on this PC runs a key** (your pick, 9.15). In Edit deck, **Shortcut on this PC** takes keys like Ctrl+Alt+1, and pressing them in any app runs that key, as a tap on the phone would. The app asks Windows for just those keys and still never watches typing. A shortcut the app uses itself, or one another key has, is refused before saving; if another app already holds it, the app says so once and the key still works from the deck.
- **New 14 December: keys that take turns** (your pick, 9.14). One key can run up to five jobs, the next one on each tap, then the first again, like scene one, scene two, scene three. In Edit deck, **Each tap** adds the next tap. The phone shows the name and icon of what the next tap runs, and "2 of 3" under it. Two-way keys could not be made in the editor before, and the phone did not show which way they would go; both now work.
- **New 14 December: volume sliders for Windows and one app** (your pick, 9.13). A **PC volume slider** key and an **App volume slider** key show the volume on the key; on the phone a tap opens a slider, and a press on the PC mutes. Still to come from your picks, after the Android app is done: Twitch, the iPhone app, plugins and a sound into the mic.
- **Now: the quality plan** ([quality-plan.md](quality-plan.md)), from the rating of 13 December (PC 4.1, phone 3.7 out of 10). Stage A, the fixes before you test, is done in 0.75.0. Next: your three short test sittings (stage B), with the test report on. Done so far (0.74.1): **the Deck page at 1920 wide** no longer puts keys under the phone's bar; a check now opens the Deck page at five widths and fails if a key is covered (6.98). Since then: **a Mic Guard warning or Levels no longer pushes the phone's keys down**; they lie over the top of the deck, and the keys they cover take no tap (5.20). **Home tells the truth** (6.99): a phone low on battery shows amber, as on the Phones page; with OBS closed the Mic card says Mic Guard works while another app (a call) has the mic open; each ring is named; "live" is said once. **A test report is built in** (8.14): turn on Settings › Privacy › Test report, and the apps time every tap, every Panic and their own CPU and memory; Copy report gives you the table for your test sittings. **The phone keeps its pairing secret in Android's own safe for keys** (5.24).
- **Your 12 December list:** 13 items, all built at least in part ([plan-12-dec.md](plan-12-dec.md)). Done whole: 6.62, 6.63, 6.64, 6.67, 6.72. Done in part, what's left is listed in each plan row: forms (6.65), dragging (6.60), help (6.66), picking an action (6.70), the phone's bar (6.61), bulk edit (6.59: keys yes; sounds, routines, phones and Manage decks not yet), live means any stream (6.68: the vertical stream counts; figures per stream, Panic on the vertical canvas and Stream Suite not yet), more streaming apps (6.69: vMix and Streamlabs count as live and Panic goes through them; Meld and PRISM wait on you), fewer steps (6.71: naming, Add OBS's scenes, copy and paste, the safe-scene hint, plan templates; rename in place, right-click and the other templates not yet).
- **Smoother and easier:** the next steps, in order, are in [plan.md](plan.md) (motion, the new key, the phone deck's five bands, the page chip, drag and drop, calmer pages). Your new wishes go into its Inbox. Building starts after your week of testing.
- **Try it on your laptop and phone:** `docs/try-the-app.md`, about 30 minutes. Tell me what worked and what didn't.
- **Then:** every design screen is built. What's left is checking on your hardware: the phone on your Asus at its real size, the home screen widget, the mini deck over a game, and the panel inside OBS.

What changed in each version: [changelog.md](changelog.md), the same words as the website's What's new.

## Where to look

| What | File in docs/ |
| --- | --- |
| What changed in each version | [changelog.md](changelog.md) |
| Every module and its steps | [modules.md](modules.md) |
| What you asked for, and what was done | [HANDOFF.md](HANDOFF.md) |
| Why things are the way they are | [decisions.md](decisions.md) |
| The 7 stages | [roadmap.md](roadmap.md) |
