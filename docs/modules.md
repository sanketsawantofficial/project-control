# Modules: one at a time

How we build from now on (owner's call, 20 November 2026): one module or screen at a time, in four steps, and nothing skips a step.

1. **Basics**: what it is for, who uses it, and how we know it works. A few lines.
2. **Design**: what it looks like and what each part says. A sketch or screenshot in `docs/design/`, words from the voice table in [brand.md](brand.md).
3. **Doc**: how it behaves, including when things go wrong. In [architecture.md](architecture.md) or the module's own section below.
4. **Code**: written and tested. Then the owner tries it on the real laptop and phone.

Each module gets its own small branch off `develop` (see "Branches" below) and its own pull request.

## Where each module stands

Done = written and checked; Draft = exists but needs a proper pass; — = not started. "Owner tried" means on the real laptop and phone.

| # | Module | Basics | Design | Doc | Code | Owner tried |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | OBS link: find OBS, connect, follow its state | Done | n/a | Done | Done | — |
| 2 | Pairing: QR code or typed code | Done | Done | Done | Done | — |
| 3 | Phone deck screen | Done | Done | Done | Done | — |
| 4 | Phone bar: Mic, Undo, Panic | Done | Done | Done | Done | — |
| 5 | Mic Guard: alert, silent mic, Check my mic | Done | Done | Done | Done | — |
| 6 | Laptop app window, one sidebar list, most used first: Home, Deck, Mic Guard, In OBS, Phones, Settings, Check connection, About | Done | Done | Done | Done | Partly: phone connected, OBS didn't react |
| 7 | OBS panel (Custom Browser Dock) | Done | Done | Done | Done | — |
| 8 | Tray icon and Panic shortcut (Windows) | Done | n/a | Done | Done | — |
| 9 | Windows installer and zip | Done | n/a | Done | Done | — |
| 10 | Android app | Done | Done | Done | Done | — |
| 11 | Download website | Done | Done | Done | Done | — |
| 12 | Deck and Panic editor in the app window | Done | Done | Done | Done | — |
| 13 | First-run tour | Done | Done | Done | Done | — |
| 14 | Pre-stream check | Done | Done | Done | Done | — |
| 15 | Action registry and settings version 2 (profiles → pages → keys; old files convert) | Done | n/a | Done | Done | — |
| 16 | Phone deck v2: swipe pages, dots, folders, profile switch | Done | Done | Done | Done | — |
| 17 | Multi-step, toggle and hold keys (editor and runner) | Done | Done | Done | Done: hold keys, keys with several steps, two-way keys | — |
| 18 | Laptop pack, more: text snippets, copy/paste, files and folders, system volume, mic everywhere | Done | Done | Done | Done: type text, copy/paste, files, folders, lock, tabs, windows, mic everywhere (Windows part untested) | — |
| 19 | Meetings pack: Teams, Zoom, Google Meet, Discord | Done | Done | Done | Done | — |
| 20 | Profiles, import/export, templates | Done | Done | Done | Done | — |
| 21 | Website Docs section | Done | Done | Done | Done | — |
| 22 | Personal setup: template catalogue (data files), "What will you use it for?", app suggestions, OBS optional, Home built from cards | Done | Done | Done | Part: catalogue, chooser, OBS optional, Home adapts (app suggestions later) | — |
| 23 | Editing, presenting and gaming packs and templates | Done | Done | Done | Done: presenting, gaming, work, editing (Resolve, Premiere Pro, CapCut, Photoshop default shortcuts; untested in each app) | — |
| 24 | Owner area on the website (encrypted: plans, wireframes, screens, branding) | Done | Done | Done | Done | — |
| 25 | Adapts to you: favourites and tidy-up suggestions from local key counts | Done | Done | Done | Done | — |
| 26 | Follows what you do: profiles switch by front app, working hours or going live | Done | Done | Done | Done: front app, going live and working hours (Windows part untested) | — |
| 27 | Make it yours: key size and density, hand side, colours, bigger text, contrast | Done | Done | Done | Done (key colours and icons; a colour per deck later) | — |
| 28 | Vertical streams (Aitum Vertical plugin), every scene a key, landscape phone, UI clean-up | Done | Done | Done | Done (vertical untested on real OBS) | — |
| 29 | More OBS keys: volume, filters, Studio Mode, virtual camera, pause recording, Mark this moment | Done | Done | Done | Done | — |
| 30 | Live chat on the phone: Twitch and YouTube with no account, in one list | Done | Done | Done | Done | — |
| 31 | Sound board: your own sounds on the laptop, a Sounds page on the phone, played into OBS | Done | Done | Done | Done (untested on real OBS) | — |
| 32 | Deck backups with Restore, and Find a key | Done | Done | Done | Done | — |
| 33 | The phone's Audio page: OBS volumes and mutes | Removed in 0.14.1 (owner) | — | — | — | — |
| 34 | "A new version is out", only if turned on | Done | Done | Done | Done | — |
| 35 | Scene pictures on scene keys, off unless turned on | Done | Done | Done | Done (untested on real OBS) | — |
| 36 | Two phones, two jobs: what each phone shows; Kick chat | Done | Done | Done | Done (Kick untested on the real site) | — |
| 37 | The phone page in Hindi | Done | Done | Done | Done (words to be read by the owner) | — |

Modules 2 to 7 and 10 were written before this way of working, so their design and doc are drafts. Each gets a proper design pass before more is added to it.

The direction widened on 20 November 2026: a control deck for streaming **and** work ([feature-map.md](feature-map.md), wireframes in [design/wireframes.md](design/wireframes.md)). Modules 15 to 21 come from it.

Next, in order: the owner tries the apps (`docs/try-the-app.md`), then the final designs' remaining screens. What each screen still misses, checked on 4 December 2026: [remaining.md](remaining.md). Modules 1 to 41 were built in the first Python app; the ones the final designs redraw say "redesign" in that table.

## The rebuild on the new stack (27 November 2026)

The owner's call: the product is rebuilt from scratch in Rust, Kotlin and Astro ([rebuild.md](rebuild.md), [rebuild-architecture.md](rebuild-architecture.md)). Each step is one or more modules with the same four steps; the screens below (42 to 82) are built in the apps.

| Step | What | Done when | Basics | Design | Doc | Code |
| --- | --- | --- | --- | --- | --- | --- |
| R1 | Foundations: the plan, the architecture, the three folders, their checks on GitHub, the sign-in signature in Rust and Kotlin, a first window, app and page | All three build on GitHub; the signing examples pass in Python, Rust and Kotlin | Done | n/a | Done | Done (0.25.0): `pc/`, `phone/`, `site/`, `apps.yml`, `tests/test_apps.py` |
| R2 | PC core in Rust, in six modules (R2a to R2f) | Rust tests drive it against the stand-in OBS and a stand-in phone | Done | n/a | Done | Done (0.31.0) |
| R2a | The OBS client and the stand-in OBS (`pc/obs`) | Every Python OBS client and stand-in test has a Rust twin, passing | Done | n/a | Done | Done (0.26.0): `pc/obs`, 44 tests |
| R2b | Settings, the deck with key ids, bringing the current app's decks over | The import reads every deck the current app writes | Done | n/a | Done | Done (0.27.0): `pc/core` deck, store and actions, 43 tests |
| R2c | Live state and Mic Guard: OBS's confirmed state, the vertical canvas, talking while muted, a silent mic, the mic check | Rust twins of the Python live and Mic Guard tests pass against the stand-in OBS | Done | n/a | Done | Done (0.28.0): `pc/core` live, micguard and levels, 38 tests |
| R2d | Actions with Panic and Undo: every action, keys with steps, Panic in one go with Undo | Rust twins of the Python action tests pass against the stand-in OBS | Done | n/a | Done | Done (0.29.0): `pc/core` runner and laptop, 39 tests |
| R2e | The encrypted link: TLS, pairing by QR and by matching numbers, sign-in | A stand-in phone pairs and signs in, and a stranger on the Wi-Fi can't | Done | n/a | Done | Done (0.30.0): `pc/link`, 25 tests |
| R2f | The hub: the deck, state, presses, Panic, Undo, levels and alerts between phones and the PC | A stand-in phone presses keys against the stand-in OBS and sees only confirmed state | Done | n/a | Done | Done (0.31.0): `pc/core` hub, `pc/link` glue, 16 tests |
| R3 | PC app in Slint, in nine modules (R3a to R3i): the screens, the Windows parts, the installer, the OBS panel | Installs and starts on Windows in GitHub Actions; the owner measures it | Done | Done | Done | Done (0.41.0): all nine modules; the owner measures it on the laptop |
| R3a | The engine: OBS found, followed and found again; the phone link with saved phones; decks on disk and the first start's offer; the check before going live; what the window shows | Tests drive the whole app without a window, against the stand-in OBS and a stand-in phone | Done | n/a | Done | Done (0.32.0): `pc/app` engine, `pc/core` precheck, `pc/obs` find, 49 new tests |
| R3b | The Midnight look in Slint: the shared parts, the sidebar, Home (module 62) and About; pictures without a screen | Every state of Home drawn from the real engine: ready, a problem, Go live anyway, live with OBS's figures, OBS closed, a small window | Done | Done | Done | Done (0.33.0): `pc/app/ui`, `words.rs`, `examples/shots.rs`, 14 new tests |
| R3c | Phones (module 67, first part): the list with rename and remove, the QR code, matching numbers, the PC announced on the home network | A stand-in phone pairs by QR and a stand-in tablet by matching numbers, drawn from the real engine; a phone browsing the network finds the PC | Done | Done | Done | Done (0.34.0): `phones.slint`, `pc/link` announce, 7 new tests |
| R3d | The Deck (module 63) and the key editor (module 64, first part): keys lit by OBS, a click runs one; editing keys, pages and decks on a copy, checked on Save | The editor's every change tested without a window; the Deck and the editor drawn from the real engine | Done | Done | Done | Done (0.35.0): `deck.slint`, `editor.rs`, `icons.rs`, 17 new tests |
| R3e | Settings (module 68, first part) with Mic Guard: profile, OBS, Panic, Mic Guard with a live meter, the check, security, privacy, remove and reset | Every change tested without a window; Start over and the live level tested against the stand-in OBS; every section drawn from the real engine | Done | Done | Done | Done (0.36.0): `settings.slint`, `setup.rs`, 8 new tests |
| R3f | The Windows parts (`pc/system`, deck-system): Ctrl+Alt+P for Panic, every laptop key (shortcuts, media, typing, apps, websites, lock, sounds, bringing an app to the front, the mic for every app), then the tray and the mic's level from Windows | Each rule tested on Linux; the Windows calls compiled for Windows here, run by the owner on the laptop | Done | n/a | Done | Started: shortcuts, laptop keys, the tray and the mic's level from Windows built, 12 new tests; feeding that level to Mic Guard next |
| R3g | The PC app's installer (`installer/pc-setup.iss`): for this Windows user only, removes the first Python app if it's there, Start menu, optional desktop and start with Windows | GitHub's Windows build makes it, installs it silently, checks the files and Start menu, starts the installed app, uninstalls it and checks nothing is left | Done | n/a | Done | Written: the script and its check in `apps.yml`; first run in Actions on the next pull request into main |
| R3h | The panel inside OBS: Panic, Undo, OBS and the mic in a dock, on 127.0.0.1 with a kept random key, Host and Origin checks | A hostile page and a guessed key get nothing; Panic from the panel mutes the mic through the stand-in OBS | Done | Done | Done | Done in code: the check, the server, the page, the address with Copy in Settings, 8 new tests; the owner adds the dock in OBS |
| R3i | First run (module 13 again): bring the current app's decks over, then a welcome with OBS's state, Pair a phone and Panic's places | Drawn from the real engine after Start over; the offer's words tested | Done | Done | Done | Done (0.41.0): the offer and the welcome; Mic Guard hears Windows' mic while OBS is closed (`follow_windows_mic`, `Hub::windows_mic`, 2 hub tests) |
| R4 | Phone app in Kotlin: pairing, the Deck and every phone screen | Runs on Android 6 and newer; tried on the owner's Asus | Done | Done | Done | Done (0.41.0): pairing by QR and by matching numbers, finding the PC again, the Deck with Panic and Undo, Mic Guard with a buzz, the check, decks, Levels, folders, Look (key sizes, tally light, Language: English or Hindi), Sounds, Twitch, YouTube and Kick chat; tried on the owner's Asus next |
| R5 | Website in Astro: every page of today's site and the owner's Studio | Netlify builds it | Done | Done | Done | Done (0.40.0): home, guide, docs, legal, the Studio (`site/scripts/studio.mjs`) |
| R6 | The switch: the downloads become the new apps | The owner has streamed with them | Done | n/a | Done | Done (0.40.0, 0.41.0): downloads switched, the old code removed, one app with no "new" in its words; the installer removes the first Python app |

## The final designs: one module per screen (27 November 2026)

The final designs (canvas: https://claude.ai/artifact/8XmHUcAbs4sEJhwgt5X4C7) are copied into [design/build-guide.md](design/build-guide.md): colours, shared parts, the key state machine, sizes, words, tests and the flows of the final pass. Each screen below is one module with the same four steps. **Basics** is the screen's review card in the canvas (why it exists, the questions asked, what changed); **Design** is its board; **Doc** is written when the module starts, into [architecture.md](architecture.md) or a section here. Work top to bottom: 38 to 41 are the base every later screen copies.

How to start a module: read CLAUDE.md, docs/HANDOFF.md and this file; read the board with the Artifact tool if the build guide isn't enough; one branch `module/<name>` off `develop`, one pull request; "Done when" is the test list.

| # | Module | Board in the canvas | Done when | Basics | Design | Doc | Code |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 38 | Midnight colours and the shared parts | Palette, Components | Every token from the build guide in `design.css`; Graphite kept as a theme; switches show On or Off; a contrast test passes; every screen still works | Done | Done | Done | Done (0.22.0): `design.css`, `tests/test_design_tokens.py` |
| 39 | Shared key logic: Switching… and Didn't work | Components, States | Pending word after 150 ms, Didn't work after 2 s, the last confirmed state after 3 s, dashed Waiting for PC when the link drops; no state from the phone's own press; Node tests for every timer | Done | Done | Done | Done (0.23.0): `keys.js`, `tests/test_keys_js.py` |
| 40 | Stand-in OBS learns the final-pass requests | Build guide 13 | Every request and event in build guide section 13 answered by `obs/fake.py` the way obs-websocket does, each with a test | Done | n/a | Done | Done (0.23.1): `obs/fake.py`, `tests/test_fake_obs.py` |
| 41 | Phone Deck, the reference screen | Phone-Deck | Header, live strip, pages, keys with picture and state, levels, bar with Panic side; folders, swipe, sizes, Hindi and phone jobs still work; every check in build guide 12 | Done | Done | Done | Done (0.24.0): `app.js`, `app.css`, `core/levels.py`, `tests/test_levels.py` |
| 42 | Pair this phone (module 2, redesign) | Phone-Pair | Finds the PC first, six code boxes over one input, Skip for now, wrong-code and no-PC states | Done | Done | Done | Done (0.46.0): `PairScreen.kt`, Skip for now opens `SampleScreen.kt` (an example deck that does nothing); `SampleTest` |
| 43 | Chat page | Phone-Chat | Chips with counts (Questions, Paid, Mentions), pin on this phone, hold sheet with Undo, Quiet, YT, TW and KK tags; plain text only | Done | Done | Done | Done (0.44.0): filters with counts (`ui/ChatScreen.kt`), $ for Bits and Super Chats, hold to Pin or Hide with Undo, Quiet with a count of new lines; pins and hidden lines clear when the stream ends |
| 44 | Sounds page | Phone-Sounds | Now playing with Stop all; Starting… until OBS confirms; groups; Play both or Stop the first; quieter music; short wait; Test mode banner; empty state | Done | Done | Done | Done (0.56.0): Now playing with Stop all, Starting… until OBS confirms (`nowPlaying` from `pc/core/src/live.rs`), empty state. Test mode (0.46.0): `sound_test`, the board's source set to monitor only so only the streamer hears it, a banner with Turn off while on, never kept over a restart. Groups as buttons with All (`soundGroups` in `phone/shared/.../ui/SoundGroups.kt`), Play both on a second OBS source, quieter music (OBS's desktop sound to 30% while the board plays, back once quiet), and a second tap within 600 ms plays once (0.56.0) |
| 45 | Preview page and Preview first | Phone-Preview | One picture every 2 s only while open; Preview first (Studio Mode) with Next and On air; transition; Hiding… and Showing… for sources | Done | Done | Done | Part (0.44.0): the Preview page (`ui/PreviewScreen.kt`) with a 320-wide picture about every 2 s while open, Preview first on or off, a scene into Preview, On air (`picture`, `preview_first`, `preview_scene`, `on_air` in `pc/core/src/hub.rs`). 0.46.0: Next puts the following scene in Preview, skipping the one on air (`nextScene`); the transition from OBS's own list (`transition` message, `transition` and `transitions` in the state, chosen only once OBS says so). Hiding… and Showing… with every key's wait (`ui/KeyPress.kt`): after 150 ms the key says what it's doing (Switching…, Muting…, Unmuting…, Hiding…, Showing…, Working…), Didn't work after 2 s with no answer or at once when OBS refuses, then OBS's state after 3 s; a state change from OBS ends the wait at once |
| 46 | Panic: one tap, then Undo | Phone-Panic | One tap hides at once; each row ticks on its own confirm; Bring back one item; Undo all waits; One failed and No link states; Ask first as a setting; under 300 ms to hidden (measure) | Done | Done | Done | Part (0.43.0), except the measurement: the sheet (`PanicScreen.kt`) ticks each line from OBS's answer; Bring back, Try again, Undo all; Ask first in Settings › Panic (off). Done (0.59.0) but the measurement: Pick what to hide (`panic_only` in `pc/core/src/hub.rs`, `PanicAsk` on the phone) and Hold to end the stream (`HoldToEnd`). Under 300 ms is still to measure on the laptop |
| 47 | Mic Guard alert (module 5, redesign) | Phone-MicGuard | Unmute waits for OBS; Didn't work path; calls version; silent mic steps; Pause 10 minutes; the bar stays; no sound on the PC | Done | Done | Done | Started in the app: Unmute (done only when OBS says so, Didn't work otherwise), I meant it, Pause 10 minutes (back on by itself; Home and the check say so). Done (0.58.0): the calls version (OBS closed, Teams or Zoom open: in your call, Unmute in Teams, Mute everywhere), the silent mic's two checks with Check again (Listening…, Didn't work after 10 s) and I'm quiet on purpose, Your voice right now (`voice`) |
| 48 | Before you go live (module 14, redesign) | Phone-PreLive | Problems first, passing checks folded; Fix the safe ones; pop-ups reminder; countdown 3, 5 or 10 s; On air only after OBS confirms; OBS missing state | Done | Done | Done | Done (0.43.0): `fix` `safe` and `passed` in `pc/core/src/hub.rs`; `CheckScreen.kt` with the countdown; tests in `core/tests/hub.rs` and `CheckTest` |
| 49 | Look: pages, bar and text size | Phone-Look | Pages: order, show or hide, Main first; Bar editor up to 5 with Panic side; Text size 100 to 200% | Done | Done | Done | Done (0.54.0). From 0.44.0: the bottom bar with Mic, two pinned keys, Undo and Panic; key colours and icons; Pages on this phone (Earlier, Later, Show, Hide; never all hidden); Text size 100 to 200%. Panic in the bar, Left or Right (0.46.0, kept on forget; on its side Panic stays at the bottom corner). Pinned keys chosen on the phone too (0.47.0). Done (0.54.0): Look › This phone: Buzz when I tap, Lock to upright, Hide the phone's bars, and the phone's name on the PC with Rename and Unpair this phone (`rename_me`, `forget_me`, handled by the PC app's engine like its own Phones page; `ui/PhoneOptions.kt`) |
| 50 | Tablet layout | Tablet-Deck | Live strip; 6 columns with chat beside; the Work layout (call keys, focus, desk sign, snippets) | Done | Done | Done | Most (0.46.0): 5 columns from 600 dp wide, 6 from 900 at Large and Medium (`tabletColumns`); from 900 a 300 dp panel beside the keys with Chat or Work (the focus ring and the desk sign) (`hasSidePanel`). Done (0.58.0): call keys and Snippets in Work (`callKeys`, `snippetKeys`); the desk sign there goes through the PC |
| 51 | Tally light and desk sign | Phone-Tally | On air, Ready, REC, Off air and NO LINK from OBS only; desk sign In a meeting, Focus, Free, Back soon; no meeting names; buttons hide after 3 s | Done | Done | Done | Done (0.44.0): `TallyScreen.kt` (`tallyState`), the PC follows Studio Mode's preview (`pc/core/src/live.rs`); the desk sign is chosen on the phone. Buttons stay shown; a key (`sign.set`) and the focus timer set the sign through the PC (0.58.0) |
| 52 | Show plan and timers | Phone-Plan | Parts with times, cues with a buzz, repeating timers, Break to BRB and back, Next switches the scene, overtime warning | Done | Done | Done | Done (0.62.0; most in 0.45.0): `ui/PlanScreen.kt` (parts, `partLeft`, `cueBetween`, `reminderBetween`), the phone's own clock ticking once a second while it runs, Next through the PC's `scene` message. Break (0.46.0): the first OBS scene named BRB, Break or Be right back (`breakScene`, whole words), I'm back puts back the scene that was on air, both through `scene`. 0.62.0: the plan is kept on the PC (`pc/core/src/plan.rs`, in the deck file as `plan`): Settings › Show plan edits it, phones send theirs (`plan`) and follow the PC's part (`planRun`, timed on the phone's clock); Next, Start and Stop are the PC's (`plan_next`, `plan_start`, `plan_stop`), so every phone and key agrees. A phone's own plan goes to the PC once |
| 53 | Android extras | Phone-Extras | Quick Settings tiles, widget and lock screen for streaming and work (Mute everywhere, Focus, Desk sign); Not connected instead of guessing | Done | Done | Done | Part (0.55.0): five Quick Settings tiles (`QuickTiles.kt`; Panic only opens the app's question; Save clip and Mute everywhere through the `quick` message, two fixed names the PC maps to built-in actions; Focus and Desk sign the phone's own) and a notification while live (`LinkService.kt`, a foreground service of the connected device type, started from the window, ended when OBS says the stream is over) that keeps the one link (`DeckApp.kt`) open with the app closed. Words from `ui/Quick.kt`, tested. The home screen widget comes next |
| 54 | Phone on its side | Phone-Landscape | 5 × 2 keys and the rail with Panic in the same place | Done | Done | Done | Done (0.45.0): wider than tall and under 600 dp high (`onItsSide`): keys 5 across at Large and Medium (`sideColumns`), the bar a 96 dp rail on the right, Panic last so always at the bottom corner |
| 55 | Effects and battery | Phone-Effects | Auto, Full, Light; Auto picks Light on weak phones; reduced motion respected | Done | Done | Done | Part (0.45.0): `ui/Effects.kt` (`effectsOn`, `LocalEffects`); the only motion is a key's small dip while pressed; weak phone from `ActivityManager` (low RAM, or 128 MB or less per app); reduced motion from Android's animator scale 0. 0.54.0: Keep the screen on (While connected, While live, Phone's setting), Dim after a minute without a tap (the waking tap never presses a key; never over a warning, a tally light or a desk sign), and Phone battery …%: plug it in while live, at 20% or less and not charging (`ui/PhoneOptions.kt`). Still to come: see [remaining.md](remaining.md) |
| 56 | First time on the phone (module 13, redesign) | Phone-Tour | Three cards (keys, bar, Panic), Skip always there, never blocks a key | Done | Done | Done | Done (0.45.0): `ui/TourCard.kt`, a card above the bar with Skip and Next (Done on the last); the keys stay usable; once per phone (`tourDone`, kept when pairing again) |
| 57 | Work deck | Phone-Work | Mute everywhere, call keys, focus ring; the Done? prompt once per block, no sound | Done | Done | Done | Most (0.45.0): Mute everywhere and the Teams, Zoom and Meet keys run from the deck; `ui/FocusScreen.kt`, the focus ring (25 or 50 min) and Done? once per block, with no sound or buzz; a break ends quietly. Done (0.58.0): Desk sign follows focus (`desk_sign`); push to talk; snippets fill in {date}, {time}, {day}; window keys |
| 58 | Editing with dials | Phone-Editing | Dials with Fine, Normal, Fast steps and a buzz per step; Shift layer | Done | Done | Done | Done (0.50.0): dials (0.45.0): `ui/Dial.kt` on each Levels row (`dialValue`, 14 dp a step), Fine/Normal/Fast, an 8 ms tick per step, the level sent when let go and shown once OBS confirms. Shift (0.50.0): a chip above the keys when a key on the page has a Shift job; the next tap runs it, then Shift turns off (`Key.shift`, `shifted` in `Deck.kt`) |
| 59 | Small phones | Phone-Small | 360 × 640: 3 columns, keys never under 96 px, levels in a sheet | Done | Done | Done | Done (0.45.0): `columnsFor` (2 Large, 3 Medium, 4 Small across at 360 dp; Small keys 72 dp wide), the top buttons on their own scrolling line, every chip row scrolls sideways, Look and Levels at most 300 dp tall. To check on the owner's Asus |
| 60 | Keys that show live numbers | Phone-Data | Numbers only after their source sends them; dashes until then | Done | Done | Done | Done (0.62.0; part in 0.45.0): three keys (Number: time live, dropped frames, sending speed) from `GetStreamStatus` (`Runner::numbers`); the phone asks about every 2 s only while one is on screen, shows dashes until OBS answers, and drops the numbers when it stops asking. Pressed, the key says its number. 0.52.0: OBS's processor use (from `GetStats`) and clips saved this stream (the app's own count of clips OBS said it saved). 0.62.0: Show plan: next part (the part and its time left, Over by … past it), Break with a timer (BRB on air, counting down, a second press comes back), both counted on the PC and sent as `keyWords` once a second while they run; a routine key says Step 2 of 4 (`progress`) |
| 61 | First run on the PC (redesign) | PC-Setup | Four steps, each says what it checks; code boxes; OBS optional | Done | Done | Done | Done (0.57.0): `FirstRun` in `pc/app/ui/app.slint`, the board's four steps: Connect OBS Studio (Find it for me, by hand, I don't use OBS, Panic's scene), Pair your phone (QR code), Pick a starting deck (`Engine::pick_starting_deck`, from `templates.rs`), Try it (`FirstTap` from the `ack`'s `pressed`); tests in `app/tests/engine.rs` and `words.rs` |
| 62 | PC Home | PC-Home | Off air check card; Live tiles from OBS (time, dropped frames, sending speed, Mic Guard); Work state | Done | Done | Done | Done (0.57.0): Panic kept on Home; the Last stream card (`Recap::scenes` and `stretches` in `pc/core/src/recap.rs`, `LastStreamCard` in `home.slint`); the desk mic's level; each phone's battery and answer time. Tests in `core/tests/recap.rs`, `app/tests/words.rs` |
| 63 | PC Deck page | PC-Deck | Keys as the phone shows them; Find a key (Ctrl+F); Live now and Work now panels | Done | Done | Done | Done (0.49.0): keys in the app (0.35.0): keys lit by OBS, a click runs one. Find a key with Ctrl+F (0.42.0). Live now on top while live (time on air, dropped frames, sending speed, Mic Guard, all from OBS) and Work now off air (the mic as OBS says, the deck on the phones, phones connected) (0.49.0, `work_now` in `pc/app/src/words.rs`) |
| 64 | Key editor and action library | PC-Edit | Tap, Hold, Double tap and Shift slots; searchable library; Try this key | Done | Done | Done | Done (0.50.0): name, colour, icon, what it does, fields, steps, folders, Try this key (0.35.0 to 0.47.0); Tap, Long press and Two taps (`Key.long_press`, `Key.double_tap` in `pc/core/src/deck.rs`, `Editor::pick_slot`, the phone's `KeyTile`). On Shift (0.50.0, `SHIFT`) |
| 65 | New deck from a template | PC-Templates | Template cards with a preview; import and export | Done | Done | Done | Part (0.49.0): Edit deck › New deck shows six templates with the names on their keys (`pc/app/src/templates.rs`, `Editor::add_deck_from`); save to a file and add from a file in Settings (0.42.0). Done (0.59.0): Name your deck, Only decks that work without OBS (`Template::obs`), Start empty |
| 66 | PC Sounds | PC-Sounds | Add, rename, volume, who hears (On stream, Only you), shown on phones; switches with words | Done | Done | Done | Done (0.56.0): Pads or List; More per sound: group, on phones, starts at, plays for, fade in and out; Play both and Quieter music switches (`pc/app/ui/sounds.slint`, `pc/core/src/sounds.rs`) |
| 67 | Phones and their jobs | PC-Phones | Jobs Deck, Chat, Tally, Clock, Desk sign, Helper with a line each; effects per phone; Identify; remove asks first | Done | Done | Done | Done (0.57.0): list, rename, remove asks first, QR code, matching numbers (0.34.0); **Opens on** Deck, Chat, Tally light, Desk sign, Clock or Helper (`PhoneJob`, `JobScreens.kt`); Identify; effects per phone; health chips (`health`, `ping`/`pong`, `read_health` in `pc/app/src/engine.rs`) |
| 68 | PC Settings | PC-Settings | Groups with Panic, Mic Guard, Before you go live, Speed and effects, Privacy; hotkeys shown; Remove and reset last | Done | Done | Done | Part (0.47.0): every group in `pc/app/ui/settings.slint`, Effects (0.46.0) and Shortcuts, listed from `shortcuts::ALL` in `pc/app/src/shortcuts.rs`. Done (0.59.0): Starting and updates (`pc/system/src/startup.rs`, `Engine::check_for_updates`), recording space in the check (`precheck::disk_space`), What happened kept 7 days (`LOG_FILE`) |
| 69 | Tray and alerts | PC-Tray | Panic with Ctrl+Alt+P; Mini deck and Mic light switches; Which alerts show; Mic Guard and phone alerts always on while live | Done | Done | Done | Done (0.54.0). From 0.49.0: the tray menu has Open, Panic, Undo, Quit (`pc/system/src/tray.rs`); silent pop-ups while the window is closed: Mic Guard always, a lost phone while live, OBS stopping while live unless turned off (`pc/app/src/tray_alerts.rs`, Settings › Alerts by the clock). 0.51.0: closing the window asks Keep running or Quit, with Remember my choice (`on_close` in `pc/core/src/deck.rs`, Settings › Closing the window). 0.53.0: a Clip saved pop-up while live, whose click shows the file in File Explorer (`new_clip` in `tray_alerts.rs`, `alert_file` in `pc/system/src/tray.rs`, Settings › Alerts by the clock › OBS saves a clip). 0.54.0: the tray menu shows or hides the mini deck and turns the mic light on or off |
| 70 | After the stream | PC-After | Chapters from marks with their source; copy for YouTube; clips; Make it a key | Done | Done | Done | Part (0.51.0): the stream's recap in the hub (`pc/core/src/recap.rs`: marks timed from OBS's live time, clips from `ReplayBufferSaved`, Mic Guard's catches), kept 7 days in `streams/`; YouTube chapters with their rules (`chapters`); the page `pc/app/ui/after.slint` with Rename, Copy chapters (Windows' clipboard, `Laptop::copy_text`), Clips and What Mic Guard caught; Home › What happened › After the stream. Make it a key and Next time come next. 0.54.0: Show for a clip (`show_file` in the `Laptop` trait, shared with the tray's Clip saved pop-up) |
| 71 | Icons and images | PC-Icons | Icon groups incl. Apps and Layout; your images; style; app keys use the program's own icon | Done | Done | Done | Done (0.61.0): the key editor's Icon, with Auto and every built-in icon in groups (`pc/app/src/icon_groups.rs`); **Your own picture…** and programs' own icons, made 96 px at most and kept in the app's folder as `picture:<id>` (`pc/core/src/pictures.rs`, `program_icon` in `pc/system/src/laptop.rs`); phones get each one once as a `key_picture` message (`send_pictures` in `pc/core/src/hub.rs`, `KeyPictures` on the phone) |
| 72 | Command palette | PC-Command | Ctrl+K: keys, scenes, sounds, routines, apps, snippets, work actions, pages, settings; inside the window only | Done | Done | Done | Part (0.46.0): `pc/app/src/palette.rs` and `CommandPalette` in `app.slint`; pages, Panic, Undo, Go live, decks, keys, scenes, sounds; routines and a Recent group (Panic first, then the last three picks) in 0.52.0; tests in `pc/app/tests/palette.rs`. Snippets and work actions join when they exist |
| 73 | Make your own theme | PC-Theme | Presets incl. Midnight and Graphite; key colours; the contrast guard; red and green keep their meaning | Done | Done | Done | Part (0.51.0): Settings › Look with Midnight, Graphite and Deep sea, and Violet, Blue or Orchid buttons (`pc/app/src/looks.rs`); the contrast guard in `app/tests/looks.rs` (text, white on buttons, links; no accent red, green or yellow). Key colours: six, picked in the editor (0.47.0). Done (0.60.0): Contrast (Soft, Normal, High; `with_contrast`), **Your own** accent from a hue that the guard darkens until white words read (`own_accent`), and Use on phones too (the deck message's `look`; `Midnight.follow` on the phone). The looks moved to `pc/core/src/looks.rs` |
| 74 | Performance and effects on the PC | PC-Effects | Effects Auto, Full, Light; hardware acceleration needs a restart (check on the owner's laptop) | Done | Done | Done | Part (0.46.0): Settings › Effects; `Theme.light` in `theme.slint`; Auto from `pc/system/src/effects.rs` (Windows' animations, memory 4 GB or less); tests in `app/tests/words.rs` and `core/tests/deck.rs`. Done (0.60.0): Reduce motion (`Theme.still`), Scene pictures on keys (`Engine::follow_scene_pictures`, a PPM from OBS read by `pc/core/src/ppm.rs`), and Hardware acceleration shown as Off: the window is drawn by the processor (decisions, 5 December 2026) |
| 75 | Add an app or game | PC-Apps | Pick a program, its icon, put it on the bar; Try it now | Done | Done | Done | Done (0.61.0): **Browse…** or the Start menu's list (`apps_in` in `pc/core/src/laptop.rs`, `Editor::set_app`); the shortcut's program read by Windows (`program_of_shortcut` in `pc/system/src/laptop.rs`); three modes (`Runner::app` in `pc/core/src/runner.rs`): Open it, Open it then switch scene (waits up to 60 s for the window; Panic stops it), Bring it to the front; the bar and Try this key from the editor. The program's icon is counted with 71 |
| 76 | Routines | PC-Routines | When and Then, each step waits for a confirm; Recent runs say where a run stopped and why; Panic stops a routine | Done | Done | Done | Done (0.62.0; part in 0.52.0): `pc/core/src/routines.rs` (When, the edge-triggered watcher, Recent runs), kept in the settings file and never in a deck file; steps run through `Runner::run_steps` (each waits for OBS, Panic stops it, one set of steps at a time); a routine not for streaming waits while live; the Routines page with its editor (`pc/app/src/routine_editor.rs`, `routines.slint`), Try it now, the palette's Run routine, and a Run a routine key (PC only, a key of its own; a routine never starts another). 0.62.0: a routine key shows its step as it runs (`progress`, like a key's own steps), and Recent runs are kept in `recent-runs.json` in the app's folder, so they outlast a restart |
| 77 | Mini deck and mic light | PC-Mini | Always on top, clicks pass to the game except on keys; See-through; Mic light that never takes focus; exclusive full screen note | Done | Done | Done | Part (0.53.0): the mic light (`pc/app/src/mic_light.rs`, `floats.rs`, `ui/float.slint`; Windows' side in `pc/system/src/float.rs`): opens without the focus (Slint's winit hook), never active, off the taskbar, clicks go through; Settings › On top of your games. 0.54.0: the mini deck (`pc/app/src/mini_deck.rs`, `MiniDeck` in `ui/float.slint`): six keys of the deck in use, Ctrl+Alt+K, drag to move, opens where it was left (`on_a_screen` in `float.rs`), never takes the focus. Clicks through the gaps between keys and See-through come next |
| 78 | Panel inside OBS (module 7, redesign) | PC-Dock | Tally, scene, mic, Mic Guard alert, Panic and Undo with their hotkeys; App closed state; works from 220 px wide | Done | Done | Done | Most (0.46.0): `pc/app/src/panel.rs` adds the scene with On air on red while live (`scene`, `live`), Mic Guard's or the silent mic's warning (`guard`, role alert), and the Panic hotkey from `shortcuts::PANIC`; the app closed state says it tries again. Still to check at 220 px wide in OBS |
| 79 | Website home | Web-Home | For work section; Midnight; the deep brand gradient on big buttons only | Done | Done | — | — |
| 80 | Download page | Web-Download | Windows and Android cards, checksums, what's new, SmartScreen help | Done | Done | Done | Done (0.46.0): `site/scripts/prepare.mjs` takes each served file's SHA-256; the home page shows it under Check your download with `Get-FileHash`, and the SmartScreen steps under the buttons |
| 81 | Help pages | Web-Docs | A topic list, search, numbered steps, Did this help (sends nothing unless pressed) | Done | Done | — | — |
| 82 | Privacy page | Web-Privacy | What goes where, in a table; only with a yes: crash reports, update check | Done | Done | — | — |

## More OBS keys (module 29)

- **Basics:** the OBS controls streamers reach for after scenes and mute: volume, filters (noise suppression, a colour look), Studio Mode and its transition, the virtual camera, pausing a recording, and marking a moment for editing later.
- **Design:** new actions in the editor's OBS group; a Filter field lists the chosen source's own filters from OBS. Each key's message says what OBS confirmed ("Mic/Aux: -6 dB", "Noise Suppression off", "Studio Mode on").
- **Doc:** website Docs "Change your deck". Rules: volume steps of 3 dB, never above 0 dB; the toggles read OBS's state back before saying it; pause and chapters need a recording; chapters need OBS 30.2+ recording Hybrid MP4.
- **Code:** `core/registry.py`, `core/actions.py` (`_obs_more`), `core/hub.py` (`obs_filters`), `obs/fake.py` (the requests, as obs-websocket names them), the editor. Tests: `tests/test_obs_more.py`, a desktop end-to-end test.

## First-run tour (module 13)

- **Basics:** a new person finds the five things that matter in a minute, and a new phone learns how the deck works. Proof: one of the owner's friends installs it and connects a phone without help.
- **Design:** the app window dims, a blue ring circles the real control, and a card beside it says what it does: Connect your phone (Show QR code), Your decks, Your safety net (Panic, Undo, the check before going live), Mic Guard, Inside OBS too. Step N of 5, Back, Next/Done, Skip the tour. The phone shows "How your deck works" once (only the lines that apply: swipe, the deck's name, hold keys, Panic, the sliders).
- **Doc:** website Docs "Getting started". Rules: after "What will you use it for?", once per laptop (Settings › Show the tour again) and once per phone; Escape skips.
- **Code:** the app window (`desktop.js` TOUR, `#tour`), the phone page (`#tips`). Tests: desktop and phone end-to-end tests; the other end-to-end tests start past the tour.

## Learns your favourites (module 25)

- **Basics:** the laptop counts key presses (per deck, on the laptop only) and suggests: most-used keys first; keys not pressed for two weeks into a folder. Proof: after a week of use, the owner's Deck page suggests their real favourites.
- **Design:** a green suggestion card on the Deck page ("Your most-used keys: put them first?", the keys, **Not now** / **Put them first**; or "Not pressed for two weeks: tuck them into a folder?", **Into a folder**). About: "Forget the counts".
- **Doc:** website Docs "Make it yours" and "Privacy"; [architecture.md](architecture.md). Rules: nothing moves by itself; at least two pressed keys before suggesting favourites; two weeks of counting, with the deck in use, before calling keys quiet; identical keys are moved one by one.
- **Code:** `core/usage.py` (`Usage`, `favourites_first`, `into_folder`), `core/hub.py` (`press` counts, `suggestions`, `apply_suggestion`), the app window. Tests: `tests/test_usage.py`, a desktop end-to-end test.

## Decks that switch by themselves (module 26)

- **Basics:** the phone shows the right deck without a tap: Meetings when Teams or Zoom comes to the front, the live deck while streaming. Off unless turned on per deck. Proof: on the real laptop, Meetings comes up when Zoom is clicked, and Streaming when the stream starts.
- **Design:** Deck page, under the deck names: "Comes up by itself: when Teams or Zoom is in front, and while you're live" or "Comes up when you pick it", with **Switch by itself…** / **Change**. The dialog lists programs its starting deck is for and programs open now, a box for another program, and **And while I'm live**. The phone shows a message saying why it switched.
- **Doc:** website Docs "Decks for every job" and "Privacy"; [architecture.md](architecture.md). Rules: edge-triggered (a deck picked by hand stays until the program in front changes); one live deck; the deck from before comes back when the stream ends unless the person changed it; the editor saves to the deck it was editing even if the phone's deck changed meanwhile.
- **Privacy:** only the program's file name, read on the laptop every 1.5 s while some deck asks for it; never window titles or screen contents; never sent anywhere. Browser tabs can't trigger a switch for that reason.
- **Code:** `core/autoswitch.py`, `core/settings.py` (`Profile.apps`, `on_live`), `core/hub.py` (`watch_front_app`, `set_switch_rules`), `system/win/laptop.py` (`front_program`, `open_programs`), the app window. Tests: `tests/test_autoswitch.py`, desktop and phone end-to-end tests.

## Vertical streams, every scene, a cleaner UI (module 28)

- **Basics:** the owner has more than 10 OBS scenes and only the first 8 showed: every scene now gets a key, and scenes added later are offered. Many streamers also stream vertically (TikTok, Shorts, Reels) with the Aitum Vertical plugin: its scenes, go live, end, record and clips are keys, and the phone shows the vertical stream. And the whole UI got a pass for misplaced elements.
- **Design:** Deck page notice "N scenes in OBS have no key yet" with Add them / Not these. Phone: "Vertical off air" or "Vertical live 12:34" next to the scene on air; a Vertical page; landscape puts the bar on the right; a fade where a page scrolls; a clearer pairing screen. Laptop: the deck list and sharing hide while editing; the keyboard tip sits under Panic; passed checks as small ticks; buttons never wrap; content centred; the window opens at 1100×700 to fit a 1366×768 screen.
- **Doc:** website Docs "Vertical streams", "Change your deck", "Using the deck"; [architecture.md](architecture.md).
- **Code:** `core/deckgen.py`, `core/live.py` (scene list, vertical), `core/vertical.py`, `core/actions.py` (`_vertical`), `core/hub.py` (`missing_scenes`, `add_scenes`), `obs/client.py` (`vendor`), `obs/fake.py` (scenes added, the plugin's vendor requests and events), the phone page and the app window. Tests: `tests/test_scenes.py`, `tests/test_vertical.py`, `tests/test_vertical_e2e.py`.
- **Untested on a real OBS:** the vertical plugin (requests from its source, version 1.6.8).

## Before you go live (module 14)

- **Basics:** the last line of the safety net. A key that starts the stream first checks what would embarrass the streamer: practice mode, a muted or silent mic, the break scene on air, the replay buffer off when there's a Clip key, Mic Guard off. Proof: on the real laptop, mute the mic and press Go live; the phone holds it back and Unmute fixes it.
- **Design:** phone: a sheet "Before you go live" with one yellow row per problem and its fix (Unmute, Start it, Turn on), **Go live anyway** (blue) and **Not now**; "All set" and **Go live** once fixed. Laptop Home: the same list, every check, passed ones ticked. Picture: `website/src/img/check.jpg`.
- **Doc:** website Docs "Before you go live"; [architecture.md](architecture.md) (`golive`, `fix`, `check` in the ack). Rules: reads only what the app already follows from OBS (instant, nothing recorded); held back only while off air; inside a key with steps the check happens at the step that starts the stream; going live anyway is always allowed.
- **Code:** `core/precheck.py`, `core/live.py` (`seconds_since_sound`), `core/actions.py` (`before_live` hook, `checked`), `core/hub.py` (`go_live`, `fix`), `obs/fake.py` (`StartReplayBuffer`), the phone page and Home. Tests: `tests/test_precheck.py`, phone and desktop end-to-end tests.

## Make it yours (module 27)

- **Basics:** each person decides how the deck looks: on each phone (key size, text, which hand, contrast, buzz) and per key (colour, icon). Proof: the owner sets Large keys and Panic on the left on the old phone, and gives Go live an orange key.
- **Design:** phone: a round sliders button left of the deck name opens **Look on this phone** (five rows of choices, Done). Editor: **Colour** swatches (none + six) and **Icon** ("Automatic" or a grid of every icon) under the label. Keys show their colour on the icon and as a stripe on top. Pictures: `website/src/img/look.jpg`.
- **Doc:** website Docs "Make it yours"; [brand.md](brand.md) (key colours); [architecture.md](architecture.md). Rules: phone looks stay on that phone; key colours never green, red or yellow; a chosen icon stays when the action changes; Mic Guard always buzzes.
- **Code:** the phone page (Look sheet, body classes `size-s`, `size-l`, `text-big`, `hand-left`, `contrast`), `core/settings.py` (`Key.color`, `KEY_COLORS`), `core/hub.py`, the editor. Tests: `tests/test_looks.py`, phone and desktop end-to-end tests.

## Folders (module 16, the rest)

- **Basics:** a key that opens its own pages of keys (a soundboard, a page per meeting app), so a deck stays short. Proof: the owner makes a Sounds folder and uses it from the phone.
- **Design:** phone: a folder key looks like a small stack of cards and says "6 keys"; inside, **Back** is the first key on every page, the tabs show the folder's pages, and the phone's own Back button closes it. Editor: **Type: Folder**, **Open folder ›**, a "‹ Back · Main › Sounds" bar above the keys; out of the editor, a click opens a folder to look inside. **+ Add a deck › My deck** starts an empty deck, as often as wanted.
- **Doc:** website Docs "Using the deck" and "Change your deck"; [architecture.md](architecture.md). Rules: one level only; up to 10 pages; opening a folder sends nothing; keys inside count everywhere keys do (OBS use, phone limits, shared-file warnings).
- **Code:** `core/settings.py` (`Key.folder`, `Settings.find`, `leaf_keys`), `core/hub.py`, `core/sharing.py`, the phone page, the editor, `templates/empty.json`, Android Back (`MainActivity.onBackPressed` asks the page first). Tests: `tests/test_folders.py`, phone and desktop end-to-end tests.

## Share your decks (module 20, the rest)

- **Basics:** save one deck or all of them to a file; add decks from a file on another laptop, or from a friend. Proof: the owner saves all decks, adds them on a second Windows account, and they work.
- **Design:** Deck page, **Share** row: Save this deck to a file · Save all decks · Add decks from a file…; the first-run question links to it ("Moving from another laptop?"). Adding opens **Add decks from a file**: the decks with pages and keys, then notes for keys that open or type things chosen by the file, keys whose files are missing, and new names; **Add N decks** or **Cancel**.
- **Doc:** website Docs "Share your decks"; [architecture.md](architecture.md), "Decks file". Rules: the file holds decks only (never Panic, Mic Guard or phones); the preview adds nothing; names never clash ("Meetings 2"); an unused empty deck makes way; the phone keeps its deck; at most 20 decks; files up to 512 KB; a newer file format is refused; a whole `settings.json`, old or new, works too.
- **Code:** `core/sharing.py` (`export_decks`, `read_decks`, `Incoming`), `core/hub.py` (`add_decks`), `web/app_window.py` (`export`, `import_check`, `import`), the app window. Tests: `tests/test_sharing.py`, two desktop end-to-end tests.

## Keys with several steps (module 17)

- **Basics:** one tap runs several steps in order, with waits: "Go live" = starting scene, wait 3 s, unmute, start stream. For streamers' routines and work ("open the standup link, wait, mute Teams"). Proof: the owner makes a Go live key and it runs in order on the real laptop.
- **Design:** editor drawer: **Type: One action / Several steps**; a numbered step list (click to change one; ↑ ↓ ✕), **+ Add step**, **+ Add wait**. Phone: the key's line says "4 steps", then "Step 2 of 4 · waiting" while it runs; the key's icon is a bolt unless one is chosen.
- **Doc:** [architecture.md](architecture.md) (settings `steps`, the `progress` message), website Docs "Change your deck". Rules: steps run one after another; the first failure stops the rest and says which step; Panic stops a running key; one key runs its steps at a time; a key with a step that ends the stream must be held; at most 12 steps and 60 seconds of waiting; a wait is never a whole key.
- **Code:** `core/settings.py` (`Key.then`, `steps`), `core/registry.py` (`wait`, step-only), `core/actions.py` (`run_steps`, `stop_steps`), `core/hub.py` (progress to the pressing phone), the phone page and the editor. Tests: `tests/test_steps.py`, end-to-end in the phone and desktop tests.

## Decks for every job (modules 16, 19, 20, 22, 23: first pass)

- **Basics:** a deck for each job, picked on first run, switched in one tap from the phone or the laptop. Works without OBS. Proof: the owner sets up Meetings and Work, and Teams mutes from the phone.
- **Design:** phone: deck name at the top right opens "Your decks"; pages swipe, with dots; hold keys fill a bar. Laptop: "What will you use it for?" cards; the Deck page lists the decks with Rename, Remove, + Add a deck; Home shows "Ready" for a deck without OBS. Pictures: `website/src/img/decks.jpg`, `meetings.jpg`, `work.jpg`, `app-chooser.jpg`.
- **Doc:** website Docs "Decks for every job", "Using the deck", "Change your deck". Behaviour: switching is shared by all phones (the laptop keeps the deck in use); one Panic for all decks; an app key brings the app to the front and presses its standard shortcut, or says "Teams isn't open"; Discord keys never change the window; the bar (Mic, Undo, Panic) shows on an OBS deck or while OBS is open.
- **Code:** `core/registry.py` (micro controls), `core/templates.py` and `project_control/templates/*.json`, `core/hub.py` (profiles), `web/app_window.py` (`add_templates`, `use_profile`, `rename_profile`, `remove_profile`, `skip_welcome`), the phone page and the app window. Tests: `test_registry.py`, `test_templates.py`, the phone and desktop end-to-end tests.
- **Untested on Windows:** bringing a window to the front and each app's shortcut. The owner's first test: Teams or Zoom in a call, Mute from the phone.

## Live chat on the phone (module 30)

- **Basics:** streamers use a phone as their chat reader. The owner wants it free and simple: no account, no key.
- **Design:** Chat is the last page to swipe to (a number on its tab counts new messages); each line a viewer's name and their words, YT or TW in front when both are on; the status line ("Twitch: name · YouTube: live") and **Open in YouTube** at the top; **New messages ↓** when reading back. Picture: `chat.jpg`.
- **Doc:** website Docs "Live chat on your phone". Twitch: the laptop reads the channel's public chat anonymously (`justinfan`, read-only, it can never write), keeps the last 100 messages, reconnects by itself. YouTube: the laptop reads the stream's public chat page with no account (unofficial; 0.7.2), finding the stream from the channel's live page or Live tab, as soon as OBS goes live and then every 15 seconds (every minute while off air). Plain text only; only YouTube links open.
- **Code:** `core/chat.py`, `core/hub.py` (`set_chat`), Settings card, the phone page (`#chat`), the Android app (`openLink`). Tests: `tests/test_chat.py` (a pretend Twitch chat server), a phone end-to-end test.

## Sound board (module 31)

- **Basics:** new streamers want a sound pad like the paid ones, but simple: their own meme sounds, one tap on the phone, heard on stream.
- **Design:** laptop Sounds page (sidebar, under Deck): **+ Add sounds** (or drop files on the page), **Stop sounds**, "Where sounds play" (Into OBS / This laptop's speakers), a tile per sound with ▶, a volume slider, Rename, Delete, drag to reorder (the tile under it is outlined). The last box of the grid adds sounds (click, or drop files on it: "Drop to add"). **All sounds** master volume at the top; every volume a slider that snaps in steps of 5. Phone: a Sounds page to swipe to, a key per sound and **Stop**. Pictures: `app-sounds.jpg`, `sounds.jpg`.
- **Doc:** website Docs "Sound board". Files stay in the sounds folder on the laptop; phones get names only. Into OBS: one media source named after the app, added to the scene on air the first time a sound plays there, set to monitor and output. Nothing is bundled.
- **Code:** `core/sounds.py` (`SoundLibrary`, `SoundPlayer`), `core/hub.py` (`play_sound`), `web/app_window.py` (`/api/sound`, `sound_*` actions), the stand-in OBS (`CreateInput`, `CreateSceneItem`, `TriggerMediaInputAction`…), both pages. Tests: `tests/test_sounds.py`, phone and desktop end-to-end tests.
- **Untested on Windows:** the media source in real OBS and the speakers fallback. The owner's first test: two sounds, tapped while recording.

## The first modules, written up (modules 2, 3, 4, 5, 7, 10, 18, 23)

Their code came first, in stage 1 and 2; these are the design and doc steps, from the screens as built ([design/README.md](design/README.md), "Screens as built").

### Pairing (module 2)

- **Design:** Phones page: a name box ("Phone"), **Show QR code**, the yellow line "Don't show this on stream: anyone who scans it can press your keys", the code, Done, and "Camera can't read it? Use a 6-digit code". Paired phones on the right with **Rename** and **Remove**. On the phone: "Pair this phone" with the two steps and a box for the 6-digit code. Picture: `app-phones.jpg`.
- **Doc:** [architecture.md](architecture.md) (pairing, signed messages); website Docs "Connect your phone". Each phone has its own name; its model replaces "Phone"; names never repeat.

### Phone deck screen (module 3)

- **Design:** a header with the tally ("Live 1:02:05", "Off air", "OBS is closed"), the scene on air and the vertical stream under it, the sliders button and the deck's name. Page tabs, keys (icon, name, one line of state), dots for pages, the bottom bar. A key lights green with "On air" only after OBS confirms it. Sizes: Large (2 across), Medium (3), Small (4), List. Pictures: `deck.jpg`, `small.jpg`, `list.jpg`, `folder.jpg`.
- **Doc:** website Docs "Using the deck"; [brand.md](brand.md) for sizes and colours.

### Phone bar (module 4)

- **Design:** always at the bottom, the same on every page: **Mic** (says "Mic on", "Mic muted" or "No mic", red when muted), up to two pinned keys, **Undo** (greyed until there is something to undo), **Panic** (red, always last, on the side the person chose). On its side, the bar moves to the right edge. Pictures: `deck.jpg`, `panic.jpg`.
- **Doc:** website Docs "Using the deck" and "Panic and Undo"; module 21 for pinned keys.

### Mic Guard (module 5)

- **Design:** talking while muted turns the whole phone red: "You're talking, but your mic is muted", **Unmute now** and **I meant it**, and the phone buzzes. A silent mic while live gets a calm yellow line. On the laptop: an on/off switch and **Check my mic** (5 seconds quiet, 5 seconds talking) with a progress bar. Pictures: `mic-guard.jpg`, `app-micguard.jpg`.
- **Doc:** [architecture.md](architecture.md) (Mic Guard); website Docs "Mic Guard". It reads a sound level only; nothing is recorded.

### The panel inside OBS (module 7)

- **Basics:** Panic, Undo and Mic Guard inside OBS itself, for a streamer who keeps the mouse on OBS.
- **Design:** a narrow dark panel: the tally ("Live"), the scene on air, the mic ("Mic on"), **Panic** and **Undo** side by side, and how many phones are connected. Picture: `dock.jpg`.
- **Doc:** website Docs "The panel inside OBS". In the app, **In OBS** shows the address and **Copy**; in OBS, Docks › Custom Browser Docks, paste, Apply. The address carries the laptop's key and works only on this laptop; if the app is closed the panel says so and comes back by itself. Code: `web/dock.py`.

### Android app (module 10)

- **Design:** the first screen: "Connect to your laptop", **Scan QR code** (blue), or type the address and **Connect**. While looking: "Connecting to your laptop…" with the address. Laptop off: "Can't reach your laptop", what to do, "Looking for 192.168.1.23:8765…", **Try again now**, **Scan a new QR code**, **Type the laptop's address**. Then the deck, full screen, screen kept on.
- **Doc:** website Docs "The Android app". Rules: only home-network laptops; the camera only while scanning; a camera scan opens the browser and offers **Open in the app**; with the laptop off it looks every 4 seconds and connects by itself; a page that hasn't loaded in 10 seconds goes back to that screen; Back closes an open folder, otherwise sends the app to the background. Code: `android/`.

### Laptop pack, more (module 18)

- **Design:** in the editor's "This laptop" group: Type a text snippet, Open a folder, Open a file, Lock this laptop, and Mic everywhere on/off, Mute and Unmute the mic everywhere. The key's message says what Windows read back: "Mic muted for every app".
- **Doc:** website Docs "Use it for work". Keys that open, type or press shortcuts are made on the laptop only.

### Editing, presenting and gaming (module 23)

- **Design:** the Editing deck: a page each for Resolve, Premiere, CapCut and Photoshop, the keys named for the job ("Split", "Add edit", "Mark in", "Marker", "Export"). Picture: `app-chooser.jpg` (the deck to pick).
- **Doc:** website Docs "Decks for every job". Each key brings its app to the front and presses the app's own default shortcut; changed shortcuts need **Press a shortcut** instead. The editor's hint says so.

## Branches

- `main`: what the owner can download. Always working.
- `develop`: the one working branch. Each module is a short branch off it, named after the module, like `module/key-editor`, merged back through a pull request and then deleted.
- Old branches are deleted once merged.

## Module 6: the laptop app window

**Basics.** The streamer's home on the laptop: is OBS connected, am I live, are the phones connected, and Panic within reach. Opening the app from the Start menu shows it; closing it leaves the deck running in the tray. It works when someone who has never seen it connects a phone and finds Panic without help.

**Design.** A window of its own (Microsoft Edge in app mode: no tabs, no address bar), dark, with a sidebar: Home, Phones, Deck, Mic Guard, In OBS, About. Home: a big status card (Live with the clock, or Off air; the scene on air), Panic and Undo as the biggest buttons, then four tiles: phones, mic, recording, replay buffer. Phones: QR code with the "don't show on stream" warning, the typed-code fallback, paired phones with Rename and Remove (each name unique; a phone sends its model when it connects), and "Yes, pair it" when a phone typed the code. Deck: the keys as the phone shows them (editing is module 12). Mic Guard: on/off switch and Check my mic with a progress bar. In OBS: the panel address with Copy.

**Doc.** `project_control/ui/desktop/` is the page; it reads `/api/state` once a second while the window is open and acts through `/api/do`, both laptop-only with the laptop key and our own Origin. `window.py` opens Edge with its own profile in the settings folder; without Edge, the default browser. The tray menu and a second click on the Start menu icon open the same window. The old `/setup` page stays as a plain fallback.

## Module 12: the deck and Panic editor

**Basics.** Change the deck without touching a file: add, change, move and delete keys; add, rename and delete pages; choose Panic's steps. Laptop only. It works when a streamer adds a key for a new OBS scene and sees it on the phone straight away.

**Design.** In the app window's Deck page, **Edit deck** turns the keys into dashed tiles and adds **+ Add key** and the page buttons. Clicking a key opens a panel on the right: label, "What it does" (OBS steps and laptop steps in two groups), then only the fields that step needs, with OBS's own scene and source names to pick from. Under the keys, Panic's steps with Remove, and a row to add one (mute, hide, cut to a scene, unmute, show). **Save** or **Cancel** at the top.

**Doc.** The editor works on a copy; only Save sends it (`/api/do` `save_deck`). The server checks it exactly like the settings file (`settings.parse`): a bad key is refused with the reason, and nothing changes. A saved deck is written to the settings file and sent to every phone at once. Phones can never edit (rule in CLAUDE.md); only this laptop's window can, with the laptop key.

## Module 11: download website

**Basics.** One page where anyone can download the Windows app and the Android app and learn to set them up in a few minutes. Hosted on Netlify from this repository. It works when a stranger with an old laptop gets from the page to a working deck without help.

**Design** (second pass, 20 November): the hero shows the laptop app with the phone in front; a live build line; a "how it works" diagram; a tabbed tour of the laptop app; six feature tiles; What's new beside Coming next; an illustrated guide page. The first pass, top to bottom:

1. A top bar that stays put: logo, links, a Download button.
2. The pitch on the left, the real deck in a phone frame on the right. Download buttons: the visitor's device first (Windows on a PC, Android on a phone), each with its size.
3. Four plain facts: no account, works in the phone's browser, Windows 10 or 11, free. Nothing we haven't measured.
4. "Ready in three steps": laptop, phone, OBS (optional).
5. Four features in tiles, coloured by meaning (green on, red danger, blue information).
6. "Big keys. Plain words.": three real screens (live, after Panic, Mic Guard), taken from the app by `website/screenshots.py`.
7. Privacy card, folding help, a last Download band, footer.

**Doc.**

- The pictures are real screens: `python website/screenshots.py` takes them from the phone page with the stand-in OBS. Run it again whenever the phone page's look changes.
- The page is built by `website/build.py`, which fills in the name and version from `project_control/__init__.py` and writes `website/public/`.
- Downloads come from the GitHub release "Latest test build". The repository is private, so the build fetches the files with a read-only token (Netlify setting `GITHUB_TOKEN`) and Netlify serves them itself. Without a token, the buttons link to the GitHub release, which works only once the repository is public.
- Netlify builds the site on every change to `main`, and the build waits (up to 10 minutes) until GitHub's release for that same change exists, so the site never serves an older build. Each release carries `build-info.json` (build number and time); the site shows "Build N · updated M min ago".
- "What's new" comes from the titles of the last merged pull requests; "Coming next" is written by hand from this file.
- A QR code on the page takes a phone straight to the Android download.
- `guide.html` is the illustrated install guide, built the same way.
- No analytics, no cookies, no outside fonts or scripts. Security headers in `netlify.toml`.
- Owner's setup steps: [website.md](website.md).
