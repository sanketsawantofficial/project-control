# The production plan (14 December 2026)

The owner set the apps up on a friend's PC on 13 December, and a lot of basic setup and everyday use broke. The owner's verdict (14 December): not ready even for beta. The bar from now on is a production app of the standard people know from Elgato's Stream Deck app and Touch Portal: clear states, nothing changed by accident, predictable behaviour, plain error messages, and a first run that a non-technical person gets through alone.

This plan goes ahead of everything else in [plan.md](plan.md), including the rest of the quality plan's stages and the night list. The owner's own steps stay as they were: the release key (8.8), the three test sittings (stage B of [quality-plan.md](quality-plan.md)) and the signed installer (a stage 3 wait in [production.md](production.md)).

## The order

The owner asked (14 December) for testing, fixing and these rules to go **together, one area at a time**, not all testing first and fixes later. Each area below gets one pass that does four things before the next area starts:

1. **Test** it the way a person uses it: the walks, the stand-ins, every button.
2. **Fix** what fails, each fix with its own test.
3. **Normal mode changes nothing:** keys, decks, pages, sounds, routines and settings change only in an edit mode or a settings form opened on purpose; normal mode only runs things.
4. **Lift it to the production bar** above.

| Step | Area | Rows |
|---|---|---|
| 1 | Install, first start, one copy, updating, start with Windows, uninstall | 8.20, 8.21, 8.22 |
| 2 | First key press: pairing a phone, connecting OBS, close and reopen | 8.23, 8.24, 8.25 |
| 3 | The PC deck: keys, pages, Edit deck, the key editor | 6.102, 8.26 |
| 4 | The phone deck: keys, pages, dials, the dock, its edit mode | 5.28 |
| 5 | Other apps: vMix, Streamlabs, Elgato lights, Home Assistant, Voicemeeter | 9.10, 9.11 |
| 6 | Shortcut keys for apps: slides, meetings, editing, Discord, work apps | 6.103 |
| 7 | Sounds, routines, settings and the OBS panel | rows added as found |
| 8 | The gap list against other deck apps, shown to the owner; then the owner's picks | 9.12 |
| 9 | **Release build.** Once every area is done and every GitHub check passes on `develop`, `develop` goes into `main` with the next version and the release build goes up on the download site, the way 0.76.0 did (the owner's yes, 14 December) | 8.27 |

Each area goes into `develop` through pull requests. The owner's stage B sittings and the release key (8.8) stay theirs, unchanged.

## Steps 1 and 2: broken basics

The check for this stage is `walk.yml` (run by hand on GitHub, or by a push to a `test/` branch): `scripts/walk-windows.ps1` installs the Setup file on GitHub's clean Windows computer and walks it through Windows' own accessibility tree, the way Narrator reads it; `scripts/walk-phone.sh` installs the phone app on a clean Android 11 emulator, reads every screen the way TalkBack does, presses every button, turns the phone, makes the text large, switches dark and light, and ends with 3,000 random taps. Each run keeps its pictures and the words on every screen on the `walk-results/pc` and `walk-results/phone` branches.

| No. | What | Found by | State |
|---|---|---|---|
| 8.20 | The clean-PC and clean-phone walks (`walk.yml`), run on the downloads people have and on any branch | – | Done (14 Dec): both walks pass with 0 problems. The PC walk installs, starts, opens the app twice, updates over the running app, turns on start with Windows and uninstalls; the phone walk presses every button of the first steps and the sample deck, tap and long press, turned, big text, dark, 3000 random presses. It also found the first start's window bigger than a 1024 × 768 screen, with the first steps' Next off the screen: now a first start fits the screen, and a kept window bigger than the screen is fitted to it |
| 8.21 | **One copy at a time.** Opening the app again (Start menu, desktop icon, "try without OBS", Windows starting it) brought up a second copy with its own tray icon, which saved over the first copy's settings. Now a second start brings the running copy's window forward and ends | Walk, 0.76.0 | Done (14 Dec): the walk opens it twice and finds one copy |
| 8.22 | **Updating while the app runs.** Setup stopped (exit code 5) because the running app held its file. Now Setup closes it, and after a quiet update opens it again in the tray. Setup's "Start when Windows starts" and the app's own switch were two separate things, which started two copies at sign-in: now both are the one Windows entry, and uninstalling removes it | Walk, 0.76.0 | Done (14 Dec): the walk updates over the running app (Setup exit 0, one copy after, settings kept), finds one Windows entry and none after uninstalling |
| 8.23 | **First key press on a clean PC:** the walk goes on from the first start to pairing a phone (the stand-in phone), connecting OBS (fresh OBS with its WebSocket server off, then on with a password), adding a key and pressing it, closing and reopening | – | To do |
| 8.24 | **The phone's first run against a PC:** the emulator pairs with the PC app running on the same GitHub computer, shows the deck, presses keys, loses and finds the PC again | – | To do |
| 8.25 | Whatever the owner reports from the friend's PC, each with a walk step that would have caught it | Owner | Waits: the owner's list |

## Normal mode changes nothing (steps 3 and 4)

| No. | What | State |
|---|---|---|
| 6.102 | **PC app:** an audit of every page for changes that happen outside Edit deck or a settings form (drags, right-click menus, renames by double-click, delete keys, sliders that save). Each one moves into edit mode or gets an explicit Save; normal mode keeps only running things | Done (14 Dec): checked in the screens' code. A key click only runs it outside Edit deck; dragging, picking several keys (Ctrl, Shift, Select), the + tile, the tabs' ⋯ menu and renaming in place are all inside Edit deck; the Sounds, Routines and Settings pages are forms of their own with Save. The clean-PC walk clicks every page in normal mode |
| 5.28 | **Phone app:** the same audit: long presses, drags, dials and the settings sheet. A key press only ever runs the key; reordering, renaming and pinning only in an edit mode the person turned on | Done (14 Dec): a long press on a key, the bar or a chat only shows what it does or a tip; renaming and pins live in Settings. The phone walk taps and long-presses every key and button of the sample deck and the first steps, with 0 problems |

## Every feature run once, then improved (steps 3 to 7)

| No. | What | State |
|---|---|---|
| 8.26 | **Every key action runs:** one test presses all 185 actions through the stand-ins (OBS, the laptop, vMix, Streamlabs, Elgato, Home Assistant), checks each one's words and what it did, and checks every app shortcut is one Windows can press | Done (14 Dec): `core/tests/every_action.rs` presses all 185 against the stand-ins (each must answer in time with words; five are run by the hub or around other steps, and are named); `app/tests/every_shortcut.rs` reads every app shortcut as Windows will and checks its hint names it |
| 6.103 | **Shortcut keys that do the wrong thing.** Google Slides in a browser: "Start the slideshow" pressed F5, which reloads the browser page; Slides needs Ctrl+F5 | Done (14 Dec): Start the slideshow and Start from this slide press F5 and Shift+F5 in PowerPoint, Ctrl+F5 and Ctrl+Shift+F5 in Google Slides; tested |
| 9.10 | **Other apps' addresses as people type them:** a pasted `http://192.168.1.20:8123/` or Home Assistant's own `homeassistant.local` was refused; only a bare number worked | Done (14 Dec): a pasted http:// address with a path, and `.local` names (Home Assistant's, an Elgato light's), now read; a name is looked up when used and refused if it points outside the home network; tested |
| 9.11 | **Streamlabs keys say what happened** ("Streamlabs stream starting"), read from Streamlabs, instead of "started or stopped" | Done (14 Dec): the key reads Streamlabs' state first, so it says starting, ending or stopping; tested against the stand-in |
| (more) | Each further fault the walks and the sweep find gets a row here | – |

## What other deck apps have that we lack (step 8)

| No. | What | State |
|---|---|---|
| 9.12 | The gap list against Elgato's Stream Deck app, Touch Portal, Macro Deck and Loupedeck: each feature, which apps have it, and the effort. Shown to the owner before anything is built | Done (14 Dec): the list below, sent to the owner |
| (picks) | The owner picked all 11 (14 Dec). Now, one at a time: phone volume sliders (9.13), keys with three or more states (9.14), a PC hotkey runs a key (9.15), GIFs on keys (9.16), Philips Hue (9.17), values keys set and show (9.18), the deck in a web browser (9.19). Later, after the Android app is finished and in production: Twitch (9.20), the iPhone and iPad app (9.21), plugins (9.22), a sound key into the mic (9.23) | Now |

### The gap list (14 Dec)

Checked against [control-decks.md](design/control-decks.md) and the 185 actions in `pc/core/src/actions/table.rs`. Already ours and so not on the list: steps with waits, folders and pages, decks that come up by themselves with an app, two-way keys, long press, two taps and Shift, counters, stopwatch and countdown, per-app volume, routines on a time, an app, going live or a phone, decks saved to and added from a file, templates, text size on a key.

| Gap | Who has it | Effort |
|---|---|---|
| Keys with three or more states (each tap the next state, its own picture and words) | Elgato (multi-action switch), Touch Portal | Medium |
| Values a key can set, count and show, and a step "only if the value is" | Touch Portal, Macro Deck | Large |
| Sliders on the phone for Windows' volume and one app's volume (now only OBS's) | Touch Portal, Loupedeck (dials) | Small |
| Moving pictures (GIF) on a key | Elgato, Touch Portal | Medium |
| A key run from a keyboard shortcut on the PC (a hotkey the app registers; the app still never watches typing) | Touch Portal, Macro Deck | Medium |
| The deck in a web browser (a tablet, an iPhone, a second PC) | Macro Deck, Bitfocus Companion | Large |
| An iPhone and iPad app | Elgato, Touch Portal | Large, needs a Mac and an Apple account |
| Philips Hue lights | Elgato (plugin), Touch Portal (plugin) | Medium |
| Twitch: add a stream marker, run an ad, make a clip | Elgato, Touch Portal (plugins) | Medium, needs a Twitch sign-in on the PC |
| A sound key that plays into the mic (heard on stream and in calls) | Elgato (Wave Link), Touch Portal (plugin) | Large, needs a virtual audio device |
| Plugins and a store | All four | Large, and fetches from the internet (privacy rule): later |

## What this plan doesn't change

- Testing in the cloud doesn't replace the owner's own laptop and phone. Stage B's sittings remain the proof the scores need.
- The release key (8.8) and the signed installer stay the owner's steps.
- Licences, pricing, accounts and store listings stay in stage 6.
