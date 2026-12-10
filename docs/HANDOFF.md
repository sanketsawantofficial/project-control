# Handoff: read this first

Written on 17 November 2026 to hand the project to a new Claude account. It holds everything from the first working chat that isn't already in the other docs: what the owner asked for, what was done, what is waiting, and how to carry on. CLAUDE.md has the rules; this file has the story.

## In one paragraph

KreZ Control (said "Crazy Control") turns a spare Android phone into a stream controller for OBS Studio on a low-end Windows laptop, and catches mistakes (talking while muted, forgetting the replay buffer) before viewers do. The plan was reviewed and fixed on 15 November 2026. Building started on 16 November. Stage 1 of 7 is written and tested against a pretend OBS: three test scripts the owner must now run on the real laptop and phone. Nothing has touched real OBS, Windows or the phone yet.

## About the owner

- Streams from a low-end Windows laptop with OBS, tests on an old Asus Android phone, about 2 hours a day.
- Not a programmer. Writes short messages in informal English. Wants plain English back: short, no jargon, numbered steps.
- Wants a trusted brand that lasts, and asked for every point in the plan to be challenged.
- Prefers to keep moving: when the owner says "continue" or "go ahead", do the next sensible step without asking.

## What the owner asked for, in order

| Date | Ask | What happened |
| --- | --- | --- |
| 15 Nov | Check everything in the repo and the timeline sheet; challenge every point; make it the best it can be | Full review; five findings changed the plan. See [decisions.md](decisions.md) |
| 15 Nov | "We are not creating app, I want app support also" | Read as: add a real Android app alongside the web page. It moved to stage 3 |
| 16 Nov | Start building with a dummy name; decide the rest later | Stage 1 written under the working name "Project Control" |
| 16 Nov | Tell me what we did | Summary given |
| 16 Nov | Use the name "EZ Dock"; tell me what we need for coding, in simple words | Name set in `APP_NAME`. The coding needs are in "What coding needs" below |
| 17 Nov | Merge everything into `main`, delete the other branches, and write down all the context for a new account | This file; all work merged into `main` |
| 20 Nov | Check the whole project and report | All checks pass. Found: this file was out of date, and the stage 1 tap test doesn't sign phone messages |
| 20 Nov | Fix this file and continue | This file fixed. Stage 2 started with signed phone messages and the paired-phones file |
| 20 Nov | Merge it into `main` and continue | Merged ([pull request 1](https://github.com/sanketsawantofficial/project-control/pull/1)). Then the settings file |
| 20 Nov | "KreZ Pad for now name"; why do we need a Microsoft account? | Name set in `APP_NAME`. The Microsoft account answer is in "What coding needs" below |
| 20 Nov | Work only on the code; build everything free; I test it; then we decide pricing, Pro, accounts and backend | Recorded in [decisions.md](decisions.md) and CLAUDE.md. Then keys, Panic and Undo |
| 20 Nov | Do all the code; I'll test later; use ElevenLabs for sound if useful | The whole first usable deck written. ElevenLabs not used: nothing needs it yet (see [decisions.md](decisions.md)) |
| 20 Nov | Design it yourself; put PC app, mobile app and OBS plugin downloads on GitHub; continue | Design pass, Windows zip and Android APK built by GitHub Actions into a "Latest test build" release, and an OBS panel instead of a plugin (why: [decisions.md](decisions.md)) |
| 20 Nov | Which technologies, and are they the best? | Answered in chat: all sound; Python is the one trade-off (light enough is unmeasured) |
| 20 Nov | Will it work on every Windows PC? We want an easy exe install | Windows 10/11 64-bit. Setup.exe added: per-user install, Start menu, no console window, uninstaller |
| 20 Nov | Check everything; build module by module (basics, design, doc, code); one clearly named branch; a download website for Netlify | Review fixed a QR-address bug. [modules.md](modules.md) holds the way of working and every module's state. Branch `develop`. Website in `website/`, owner's Netlify steps in [website.md](website.md). The old `claude/...` branches could not be deleted from the cloud session: the owner deletes them on GitHub |
| 20 Nov | Put everything in `main` so I can delete the other branches | Merged; every branch is contained in `main` |
| 20 Nov | Name it "KreZ Control" (Crazy Control) | `APP_NAME` changed; docs, downloads and website follow |
| 20 Nov | "When I open the app it opens a website; I want a proper app" | The app opens its own window (Edge app mode) with Home, Phones, Deck, Mic Guard, In OBS and About |
| 20 Nov | Continue | Module 12: edit the deck and Panic in the app window, checked like the settings file, sent to the phone on Save |
| 20 Nov | Keep `main` and the website always up to date; PC app pictures; proper instructions; a rich website with what is coming | Website rebuilt: build number, What's new, Coming next, laptop app tour, illustrated guide page, phone QR. Netlify waits for each release, so no hook is needed. Rule added to CLAUDE.md |
| 20 Nov | Proper structure: comments, constants, utilities, config, files and folders, cleanly separated | Laptop app regrouped into core, link, obs, web, system, utils, ui; `constants.py`, `config.py` with `DECK_*` and `.env.example`; the web server split into one file per job; [code-structure.md](code-structure.md); a test keeps imports one-way |
| 20 Nov | Installed it: the phone connects and screens change, but nothing happens in OBS | Practice mode now shows a yellow banner everywhere; new Check connection page with Copy details |
| 20 Nov | Think bigger, like a full deck: multi-step keys, Teams/Slack/copy-paste, swipeable pages for different purposes, import/export, docs; update the plan, screens and website | New [feature-map.md](feature-map.md), [wireframes](design/wireframes.md), modules 15–21, decisions, product direction, website updated |
| 20 Nov | Continue | Module 15: action registry (`core/registry.py`) and settings version 2 with profiles; the editor builds its forms from the registry; old files convert with a backup |
| 20 Nov | Plans, wireframes, screens, branding on the website, secret, behind a hidden footer link; make it personal and dynamic for streaming, work, day to day and more; public site shows only what's coming | Private Studio (encrypted; set `OWNER_PASSPHRASE` in Netlify, open via the footer logo); personal-setup plan (catalogue, layers, rules); modules 22, 25–27; public Coming next rewritten for normal users |
| 20 Nov | Continue | Module 21: public Docs on the website (12 short pages from `website/docs/*.md`, sidebar, search, pictures), linked from the top bar and footer |
| 20 Nov | Not just OBS: a brand with lots of micro controls; smooth, detailed, easy UI | 67 actions (45 new micro controls for work, Slack, Teams, Zoom, Meet, slides and Discord, plus type text, files, folders and lock); a deck for each job from a template catalogue; "What will you use it for?" on first run; deck switching on the phone and laptop; swipe pages with dots; hold keys; works without OBS; website and Docs updated |
| 20 Nov | Continue (friends like it too) | Module 17: keys with several steps ("Go live": scene, wait, unmute, start stream), made in the editor with **Several steps**; the phone shows "Step 2 of 4"; Panic stops a running key |
| 20 Nov | Continue | Module 20: share decks. Save one deck or all to a file; add decks from a file after a preview (keys that open or type things, missing files, new names); a link in the first-run question for moving laptops |
| 20 Nov | Continue | Module 16: folders (a key that opens its own pages, Back first, the phone's Back button closes it) and **My deck** to start a deck from scratch |
| 20 Nov | Continue | Module 27: make it yours. Look on this phone (key size, bigger text, Panic left or right, high contrast, buzz); a colour and icon per key in the editor. Mic everywhere (18) waits for the owner's Windows test |
| 20 Nov | Continue | Module 14: the check before going live. A key that starts the stream waits while something's wrong (mic muted or silent, break scene, replay buffer, Mic Guard off, practice mode); the phone shows fixes and Go live anyway; Home shows the same list |
| 20 Nov | More than 10 scenes but only 8 show; vertical streams; clean up the UI | Every scene gets a key (the limit of 8 is gone) and scenes added later are offered on the Deck page; vertical streams with the Aitum Vertical plugin (scenes, go live, end, record, clips, status on the phone); UI pass: landscape phone, scroll fade, pairing screen, Home, Deck page, editor, window size |
| 21 Nov | Continue | Module 26: decks that switch by themselves (a chosen program in front, or going live; the deck from before comes back); reads only the program's file name |
| 21 Nov | Continue | Module 25: favourites. Key counts on the laptop only; the Deck page suggests putting the most-used keys first and tucking quiet ones into a folder; About › Forget the counts |
| 21 Nov | Continue | Module 13: the first-run tour (five steps on the real controls, once per laptop, About › Show the tour again) and the phone's "How your deck works", once |
| 21 Nov | Continue | Module 29: more OBS keys (volume, filters, Studio Mode and transition, virtual camera, pause recording, Mark this moment) |
| 21 Nov | A QR scanner in the Android app; a camera scan should open the app if installed, else the browser | Scan QR code in the app (ZXing); on Android the phone page offers Open in the app (Chrome intent link, browser fallback); the app accepts home-network laptops only |
| 21 Nov | Two phones got the same name; use the phone's own name | Every phone gets its own name (a second "Phone" becomes "Phone 2"); a phone tells its model when it connects (the app reads Android's maker and model; a browser reads it from Chrome's user agent) and replaces a default name only; Rename on the laptop's Phones page |
| 21 Nov | QR not working; files and settings in their own tab; Deck on top, set-once items at the bottom; the star too often; drag and drop in edit mode; a better theme; tile sizes on the phone | Scanner crash fixed (androidx.core); sidebar in two groups with a new Settings page; suggestions rare (30 presses, no scene keys, 14-day rest, on/off); drag keys and drop on page tabs; phone sizes Large, Medium, Small and List; deeper theme on both |
| 21 Nov | No Mic tile (the bar has Mic); Clip on the bottom bar; better experience | Up to two keys pinned to the phone's bottom bar per deck (drag or Pin in the editor); new Streaming and Gaming decks pin Clip and have no Mic tile |
| 21 Nov | Quitting is hidden in the tray; a standalone PC app, not a browser | The app's own window (pywebview on WebView2, Edge as fallback); Quit in the sidebar and Settings; closing the window asks keep running or quit, and can remember |
| 21 Nov | Window froze at first start; one sidebar list; green leaf and own name in Task Manager; work without OBS; start over; better UI and website; raise the version on every update | Froze fix (private helper fields); KreZ Control.exe with name and icon; efficiency mode for the window in the background; one sidebar list; Settings › OBS Studio and work-first first run; Settings › Start over; version 0.1.0 and a Version check; website and Docs refreshed |
| 21 Nov | Continue to full progress; black screen in the Android app when the laptop is off | 0.2.0: mic everywhere keys (18), working hours (26), the Android app's Connecting / Can't reach screen with retries; imports keep bottom-bar keys |
| 21 Nov | The plan list explained; README with the website; continue | 0.3.0: two-way keys (17), Editing deck (23), every module's design and doc written up; README rewritten with krez-control.netlify.app, features and progress |
| 21 Nov | Check everything asked in the chat for gaps; progress; what more | 0.4.0: the Android app sends the owner's phone name; Try it in the key editor |
| 21 Nov | Live chat on the phone, no YouTube account or API, free; smooth scrolling | 0.5.0: Twitch chat read anonymously and shown on the deck; YouTube's own chat page from the phone; Settings card; header fits the new button |
| 21 Nov | README with pictures and simple sections; redesign the website; can OBS give us YouTube chat? | 0.5.1: README rewritten with screenshots; website redesign (glass bar, glow, at-a-glance cards, feature strip, reveal on scroll, footer columns); OBS doesn't share chat |
| 21 Nov | Website too wordy, too many cards: emoji, icons, pictures; fix the stretched phone; a secret page with what's done and left | 0.5.2: simpler website; "Where we are" as the first page of the private Studio |
| 21 Nov | Put "mango" as the Studio key, no Netlify setup | 0.5.3: the build uses "mango" until OWNER_PASSPHRASE is set on Netlify |
| 21 Nov | Too many emoji, lost the professional look: doodles and a proper balance, ready to sell later | 0.5.4: line icons, step doodles, feature cards with one line, captions with a title and a line |
| 21 Nov | Improve and refine UI and UX everywhere, find and fix bugs, delete what isn't needed, brainstorm | 0.5.5: every screen audited in a real browser; two layout bugs fixed; old canvas pictures and unused styles removed; link previews; ten ideas on Where we are |
| 21 Nov | YouTube chat not showing; chat as a swipe page; Discord states; camera in Gaming; no bar on non-OBS decks, reorder pins; themes (a GTA-style one), a profile in both apps | 0.6.0: Chat page with YouTube chat inside; showBar per deck; Gaming Cam; pins swap; five themes; You (name, colour, greeting) |
| 22 Nov | Phone bars hide by themselves; Save key confusing; more editing macros (Resolve…); professional popups and toasts; Settings tidy; bulk edit; a GTA 6-style theme | 0.21.0: bars shown, Full screen in Look; Save key last and blue, Save deck on top; feedback rules with typed toasts and own dialogs; Select keys; 34 more editing shortcuts and Audacity; Neon Coast; Settings rows |
| 22 Nov | YouTube chat still not working; Deck page confusing; clicking a key does nothing; where do Sounds/Chat come from, can't move or hide them; icons instead of Remove/Edit words; Sounds boxes too big | 0.20.0: chat fixed (YouTube ignored the short browser name) and tested on real streams; keys run on click; Deck page split into using and editing; Pages on the phone card; icon buttons; compact Sounds tiles |
| 22 Nov | YouTube chat not showing during a vertical stream; OBS plays the last sound when it starts; too many backups: one automatic, your own, and Delete | 0.19.0: chat looks on the Live tab and as soon as OBS goes live; the sound source is emptied after each sound; one automatic backup plus your own, with Delete |
| 22 Nov | Audit everything with fresh eyes and list it; then do it. Website looks basic: richer How it works and Features, more doodles | 0.18.0: the audit list's bugs and screen fixes done (see decisions.md); How it works and Features illustrated; then, on the owner's word, fewer doodles with rounded corners |
| 22 Nov | Privacy policy, terms and the rest, for later; check UI/UX again; every screen size from small phones to ultra-wide | 0.17.0: privacy, terms and licences pages (contact from Netlify's CONTACT_EMAIL); every page checked at seven widths and fixed |
| 22 Nov | Main keys centred but Sounds left: continuity; audit everything, find and fix bugs, handle every error case, make it secure | 0.16.2: all tiles left-aligned; errors always answered; damaged files kept aside; link and queue limits; hostile-input tests; security checks listed in decisions.md |
| 22 Nov | Improve every smallest part of the website, the phone and the laptop app before the pictures, README and website | 0.16.1: every screen captured and checked; the fixes are listed in decisions.md |
| 22 Nov | (same request, part 2) | 0.16.0: website on the design system; phone frames with status bar; carousel; what/how/who/trust sections; README and all screenshots refreshed |
| 22 Nov | Drop more Hindi until launch; full UI/UX audit: one look across website, laptop and phone, guidelines (Apple, laws of UX), same buttons/tiles/popups/colours, safe areas, loading shimmer, Settings and wizards, themes, website trust and features, screenshots, README | 0.15.0: design system (docs/design/system.md, design.css) on phone and laptop; safe areas; skeletons; grouped Look and Settings. Website, README and screenshots next |
| 21 Nov | No audio controls in the app; no −5/+5, a slider that snaps by 5 | 0.14.1: Audio page and mixer removed; plain sliders in steps of 5 |
| 21 Nov | (approved ideas) | 0.14.0: the phone page in Hindi, Look › Language |
| 21 Nov | (approved ideas) | 0.13.0: Look › This phone shows: Everything, Keys, Chat or Sounds; Kick chat |
| 21 Nov | (approved ideas) | 0.12.0: scene pictures on scene keys, off by default, only while a phone asks |
| 21 Nov | (approved ideas) | 0.11.0: Settings › Updates, off unless turned on; Home says when a new version is out |
| 21 Nov | (approved ideas) | 0.10.0: the phone's Audio page, OBS volumes and mutes, with Show/Hide |
| 21 Nov | (approved ideas) | 0.9.0: automatic deck backups with Restore; Find a key on the Deck page |
| 21 Nov | Drop on a box of the grid, not the whole page; a master volume; steps of 5; OBS's slider jumps when a sound plays; chat raids; do all the approved ideas | 0.8.0: the add box at the end of the grid; All sounds master; −5/+5 and steps of 5; app sets OBS's slider on each play (documented); chat in bundles. The ideas follow, one version each |
| 21 Nov | Sounds: dragging files shows no place to drop them | 0.7.3: a dashed frame "Drop to add your sounds" over the page while files are dragged; the tile you move onto is outlined; "Adding 2 of 3" while files go in; a file dropped elsewhere never opens in place of the app |
| 21 Nov | YouTube chat shows an error box (blocked); would OBS's chat help? YouTube matters most | 0.7.2: the laptop reads YouTube chat from the public chat page and sends it as messages, in one list with Twitch; OBS can't pass chat on |
| 21 Nov | Downloads not working, PC and phone | 0.7.1: the release was left a hidden draft by GitHub; the release step now makes sure it's published, and the website waits it out |
| 21 Nov | A sound board like a paid sound pad: Sounds tab on the laptop, Sounds page on the phone, played on stream; hide words on common keys; installable website | 0.7.0: Sounds page (add, rename, volume, reorder, delete), phone Sounds page, sounds into OBS with monitor-and-output; icons-only bottom bar; website manifest and service worker; phone home-screen manifest |
| 27 Nov | New stack, new features and the new designs, all from scratch, with a free hand on the architecture | 0.25.0: the rebuild's plan ([rebuild.md](rebuild.md)) and architecture ([rebuild-architecture.md](rebuild-architecture.md)); step R1, the foundations of the Rust PC app, the Kotlin phone app and the Astro website, built on GitHub |
| 27 Nov | Full scratch: a free hand on the architecture, the data and the messages, for the best app we can make | 0.26.0 to 0.31.0: the PC app's core in Rust (R2: OBS, decks, live state, Mic Guard, keys, Panic, the encrypted link, the hub). 0.32.0: its engine (R3a), so the new app runs as an app |
| 5 Dec | Sounds and Chat as pages beside Main and Vertical, moved with ‹ › in edit; a settings button on the phone opening a sheet from the bottom; a better sidebar; clean up; /doctor | 0.65.0: tabs on the PC and the phone from the deck's tab order; Look as a bottom sheet; the sidebar grouped with Find anything; status.md trimmed, Gradle 9.9.1 first on PATH in cloud sessions. /doctor is a CLI command a session can't run; its checks were done by hand ([decisions.md](decisions.md)) |
| 5 Dec | A theme guide for all platforms like big brands; light, dark and a special look like Discord's GTA 6 theme; the key editor as a right-side dock; slow effects, spacing, rounded icons; Slint's notice on the website not the app, small, on a legal page; easy words | 0.66.0: `docs/design/system.md` is the style guide for all three; Daylight and Neon Coast looks (an original special look); corner and spacing tokens on the PC and the phone; the key editor slides in from the right; soft hover; Slint's badge in the download page footer and on the licences page, AboutSlint gone ([decisions.md](decisions.md)) |
| 5 Dec | Smooth animations; a deep study of what isn't right for users | `docs/design/ux-study.md`: findings from every screen picture and the code (8 animated properties on the PC, 3 on the phone), a motion plan with durations and its CPU cost, and 9 fixes in order. Nothing built yet |
| 10 Dec | Python was removed, so why Python checks? Remove them | The repo's checks and scripts are Node now, no packages: `npm test` (96 checks, each proved to fail when broken), `scripts/*.mjs`; no `pyproject.toml`, `requirements-dev.txt` or `.venv` ([decisions.md](decisions.md)) |

## What was done

1. **Plan review (15 Nov).** Every doc, all 16 screens, the blueprint and the timeline sheet were checked against current facts. Main findings: a GPL library in the plan would have forced the app open source; "Deckhand" is a registered US software trademark; Mic Guard can read OBS's own meter instead of the microphone; real testers came too late; some promises contradicted each other. Details and the full change table: [decisions.md](decisions.md).
2. **Docs rewritten** to match: [product.md](product.md), [architecture.md](architecture.md), [roadmap.md](roadmap.md), [business.md](business.md), [brand.md](brand.md), [legal-checklist.md](legal-checklist.md).
3. **Checks added.** Tests that guard the plan (links, the timeline's sums, banned words, a licence row per package, the name written in one place) and block the internet during tests. GitHub Actions runs them on every push.
4. **Stage 1 code (16 Nov)** in `project_control/` and `spikes/`:
   - `project_control/obs/client.py`: our own small OBS WebSocket client (no GPL library).
   - `project_control/obs/find.py`: reads OBS's own settings so nobody types a password.
   - `project_control/obs/fake.py`: a pretend OBS. All tests run against it; `--fake-obs` uses it by hand.
   - `project_control/core/micguard.py`: decides "talking" from level readings (1.5 s of steady sound within 3 s).
   - `spikes/obs_link.py`, `spikes/tap_speed.py` (with the phone page in `spikes/phone/`), `spikes/mic_guard.py`: the three tests. Owner's steps: [spikes/README.md](../spikes/RESULTS.md).
5. **Name set to "EZ Dock" (16 Nov), then "KreZ Pad", then "KreZ Control" (20 Nov).** It lives only in `project_control/__init__.py` as `APP_NAME`. No name check has been run on "KreZ Pad" yet. See [brand.md](brand.md#name).
6. **Timeline sheet updated** (claude.ai artifact, link in [README.md](README.md)): tabs "Plan v2" (dates from a start date), "Waits" and "What changed". Stage 1 is marked "In progress".
7. **Everything merged into `main`** on 17 November. Since then, work happens on a branch and goes into `main` through a pull request.
8. **Stage 2 started (20 Nov)** with the parts that don't depend on the stage 1 numbers:
   - `project_control/link/protocol.py`: checks every phone message: signed with that phone's secret, carries this connection's challenge, numbered in rising order, at most 20 presses a second. Refusals come with a plain reason for the phone to show.
   - `project_control/ui/phone/sign.js`: the phone's signing code, in plain JavaScript, because Chrome gives no built-in crypto to `http://` pages. A test runs it in Node and checks the laptop accepts it.
   - `project_control/link/pairing.py`: paired phones and their secrets in their own file, saved by swapping whole files.
   - `project_control/core/settings.py`: reads, checks and saves the settings file (pages of keys, Panic, Mic Guard timings). Lists every problem with its place; a broken file is moved aside and a fresh deck starts.
   - `project_control/core/actions.py`: runs every key type, Panic (one batch, with a Cut) and Undo, answering in plain words only after OBS confirms. Laptop-only steps (sounds, music keys, shortcuts, apps, websites) go through a `Laptop` interface; `FakeLaptop` stands in until the Windows code is written.
   - The stand-in OBS learned scene items, transitions, stream, recording and replay buffer requests.
   - The first usable deck: `live.py` (OBS's confirmed state, live Mic Guard, silent-mic warning), `hub.py` and `server.py` (live link, Setup page, QR and typed-code pairing), the real phone page in `project_control/ui/phone/`, `deckgen.py` (first deck from OBS scenes), `app.py` (`python -m project_control`, reconnects to OBS by itself), `laptop.py` and `win/` (sounds, music keys, shortcuts, apps, tray icon, Ctrl+Alt+P Panic). Tested with the stand-in OBS and a headless Chromium; the Windows parts are untested.
   - Downloads: `.github/workflows/builds.yml` builds the Windows zip (`scripts/build_windows.py`) and the Android app (`android/`), and publishes them as the release "Latest test build" on every push to `main`. The OBS panel is `/dock` on the laptop app.
   - Why it is built this way: [decisions.md](decisions.md).

## Where things stand

- All tests pass on Linux and on GitHub (`python -m pytest` prints the count).
- Stage 1 is waiting on the owner: run the three tests on the laptop, paste the RESULTS blocks back.
- `spikes/RESULTS.md` is empty until then. No number may be quoted in public until it is filled in.

## What to do next

Work module by module: [modules.md](modules.md) has the order and each module's state.

**The rebuild comes first (27 November 2026):** follow [rebuild.md](rebuild.md) step by step. New screens and features are built in the new apps, not in the current one, which stays on the download page until the switch.

1. **Wait for the owner's stage 1 results.** When they arrive, copy them into `spikes/RESULTS.md` and check them against the targets in [architecture.md](architecture.md#speed-targets).
2. **If a result fails**, change the plan before building more (the "What each stage must prove" table in [roadmap.md](roadmap.md)). The likely ones: Mic Guard thresholds on a real mic, tap speed under a game, the phone's Chrome version.
3. **The owner tries the app** with [try-the-app.md](try-the-app.md). Fix what they report. The Windows parts (`project_control/system/win/`) have never run, so expect fixes there first.
4. **Then what stage 2 still lacks:** an editor for keys and Panic on the laptop, and a first-run tour that leads to **Check my mic** (it exists in Setup since 20 Nov; until a streamer runs it, Mic Guard uses the -40 dB guess).
5. **Not now, by the owner's choice (20 Nov):** pricing, Pro, accounts, backend, the name search and the store developer accounts ([roadmap.md](roadmap.md#start-early-waits-that-cant-be-rushed) lists them). They come back after the owner has used and tested the free app.
6. **Update the screens.** The design canvas still says "Deckhand" and other old things; [design/README.md](design/README.md) lists what is out of date.

## Still open, on hold by the owner's choice

Licence (public source or not), licence keys, yearly plan, continuity promise. Listed with recommendations in [decisions.md](decisions.md). Don't raise them unless a task needs one.

## What coding needs (the owner asked for this in simple words)

**What the owner needs:**

| Thing | Cost | Why |
| --- | --- | --- |
| The Windows laptop with OBS 30 or newer | Already have | Where the app runs and gets tested |
| The old Asus phone on the same Wi-Fi | Already have | Where the deck runs |
| Python 3.13 (Microsoft Store) | Free | Runs the app and the tests |
| A GitHub account with this repository | Free | Where the code lives; Claude works on it from the browser |
| A Claude account with Claude Code | Your plan | Claude writes the code |
| About 2 hours a day, and one test stream every two weeks | Time | Only real hardware shows real problems |

Why a Microsoft developer account: it is the only way to put the Windows app in the Microsoft Store. The Store signs the app, so Windows and antivirus don't warn testers that it is unsafe, and it delivers updates by itself. Testers get it through a private Store link, because they can't download from this private repository. It is free for individuals but needs an ID check that takes days, so start it before stage 3. Not needed while only you run the app from source.

Later, not now: a free Microsoft developer account (stage 3), a Google Play account for $25 (stage 3), a domain (about $12 a year), and 12 people to test the Android app for 14 days.

**What the code is made of:**

| Part | Written in | Runs on |
| --- | --- | --- |
| Laptop app | Python, with aiohttp for the web server | The Windows laptop |
| Phone page | Plain HTML, CSS and JavaScript, no framework | The phone's Chrome |
| Android app (stage 3) | Kotlin, a thin shell around the same page, built on GitHub | The phone |
| Tests | pytest, against a pretend OBS | Linux and GitHub |

The owner doesn't write code. Claude writes it, the tests check it, and the owner runs it on the real laptop and phone and reports what happened.

## How to work on this project

- Read [CLAUDE.md](../CLAUDE.md) first: the rules that don't bend live there.
- Check before you push: `python -m pytest`, then `ruff check . && ruff format --check .`
- Work on a branch and open a pull request into `main`; keep `main` working.
- When a decision changes, update the matching doc and add a line to [decisions.md](decisions.md) in the same pull request.
- Anything that needs OBS, a mic or the phone: write numbered steps for the owner and record the answers in `spikes/RESULTS.md`.
- The repository is still called `project-control` and the code folder `project_control`. That is on purpose: users never see them.
