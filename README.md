<p align="center"><img src="website/src/logo.svg" alt="" width="72"></p>

<h1 align="center">KreZ Control</h1>

<p align="center"><b>Your phone, as a control deck for streaming and work.</b><br>
Big keys on any Android phone. Free. No account.</p>

<p align="center"><a href="https://krez-control.netlify.app/"><b>Website and downloads: krez-control.netlify.app</b></a></p>

<p align="center"><img src="website/src/img/deck.jpg" alt="The deck on a phone, live" width="220"> <img src="website/src/img/chat.jpg" alt="Live chat on the phone" width="220"> <img src="website/src/img/sounds.jpg" alt="The sound board on the phone" width="220"></p>

> Said "Crazy Control". In the code the name lives in one setting, `APP_NAME`. The repository and the code folder keep the old working name, Project Control; users never see it.

## In one minute

- **What:** a Windows app on your laptop and a page (or Android app) on your phone. Your phone shows big keys. Tap one and the laptop does it.
- **For:** streamers with OBS Studio, and anyone who wants one-tap shortcuts for work, meetings and editing.
- **Safe:** Panic hides everything in one tap. Mic Guard warns you when you talk while muted.
- **Private:** no account, no tracking. Nothing leaves your laptop and phone.
- **Light:** built to stay light on old laptops and old phones; heavier extras are off until you want them.
- **One look:** the phone, the laptop app and the website share one design system ([docs/design/system.md](docs/design/system.md)).

## Download

Everything is on **[krez-control.netlify.app](https://krez-control.netlify.app/)**:

| What | For |
| --- | --- |
| Windows app | Windows 10 or 11. Installer, or a zip with no install |
| Android app | Optional. Full screen, stronger buzz, its own QR scanner |
| Docs | How to set up and use every part |

Every update gets a new version number (now **0.16.2**).

## Set up in 3 steps

1. **Install** the app on your laptop. Streaming? Turn on OBS's remote control (Tools › WebSocket Server Settings).
2. **Pick** what you'll use it for: streaming, meetings, work, editing…
3. **Scan** the QR code with your phone. Done.

<p><img src="website/src/img/app-chooser.jpg" alt="What will you use it for?" width="440"> <img src="website/src/img/app-phones.jpg" alt="Phones: the QR code" width="440"></p>

## Features

### Streaming (with OBS Studio)

- A key for every scene, built from your OBS by itself.
- Mic, camera, clips, recording, volume, filters, Studio Mode, virtual camera, chapter marks.
- Vertical streams (TikTok, Shorts, Reels) with the Aitum Vertical plugin.
- A key lights up only after OBS confirms it.

<p><img src="website/src/img/deck.jpg" alt="Live deck" width="220"> <img src="website/src/img/vertical.jpg" alt="Vertical streams" width="220"> <img src="website/src/img/steps.jpg" alt="A key with several steps" width="220"></p>

### Safety (free forever)

- **Panic:** one tap mutes your mic, hides your camera, cuts to your break scene. **Undo** puts it back. Also Ctrl+Alt+P.
- **Mic Guard:** talking while muted turns the phone red and buzzes.
- **Check before going live:** mic muted? replay buffer off? You're told first, with one-tap fixes.

<p><img src="website/src/img/panic.jpg" alt="After Panic" width="220"> <img src="website/src/img/mic-guard.jpg" alt="Mic Guard" width="220"> <img src="website/src/img/check.jpg" alt="The check before going live" width="220"></p>

### Live chat and sounds

- YouTube, Twitch and Kick chat on your phone, in one list. No account, no key. Built to stay calm in a raid.
- A sound board: your own sound files, tapped on the phone, heard on stream through OBS. One volume for all and one per sound.
- Chat and Sounds are pages to swipe to; Mic, Undo and Panic stay at the bottom.

<p><img src="website/src/img/chat.jpg" alt="Live chat" width="220"> <img src="website/src/img/sounds.jpg" alt="Sounds on the phone" width="220"></p>
<p><img src="website/src/img/app-sounds.jpg" alt="The Sounds page on the laptop" width="440"></p>

### Work, meetings and editing (no OBS needed)

- Shortcuts, typed text, apps, websites, folders, files, music keys.
- Mute your mic for every app at once.
- Teams, Zoom, Google Meet, Slack, PowerPoint, Discord.
- DaVinci Resolve, Premiere Pro, CapCut, Photoshop.

<p><img src="website/src/img/work.jpg" alt="The Work deck" width="220"> <img src="website/src/img/meetings.jpg" alt="The Meetings deck" width="220"> <img src="website/src/img/decks.jpg" alt="Switch decks" width="220"></p>

### Your decks

- A deck for each job, with pages and folders.
- One key, several steps ("Go live": scene, wait, mic on, go live).
- Two-way keys: tap once for one job, again for the other.
- A bottom bar with your two favourite keys, beside Mic, Undo and Panic.
- Decks that switch by themselves: when Zoom comes to the front, during working hours, or when you go live.
- Save decks to a file and share them. Backups are made by themselves, with **Restore**.
- **Find a key** on big decks.

### Your phone, your way

- Key size: Large, Medium, Small, or a List.
- Five themes, bigger text, high contrast, Panic on the left or right, a colour and icon per key.
- Two phones, two jobs: one shows chat, the other your keys.
- Scene pictures on scene keys (off until you want them), and the deck in English or Hindi.

<p><img src="website/src/img/look.jpg" alt="Look on this phone" width="220"> <img src="website/src/img/pictures.jpg" alt="Scene pictures on scene keys" width="220"> <img src="website/src/img/list.jpg" alt="Keys as a list" width="220"></p>

### The laptop app

- Its own window with its own icon. Close it and your phone keeps working; **Quit** when you're done.
- Edit keys by dragging them. **Try it** before saving.
- Settings grouped by use: streaming, your decks, you and look, the app, start over.
- "A new version is out", only if you turn it on.
- A panel inside OBS with Panic and Undo.

<p><img src="website/src/img/app-home.jpg" alt="Home" width="440"> <img src="website/src/img/app-deck.jpg" alt="The deck editor" width="440"></p>
<p><img src="website/src/img/app-settings.jpg" alt="Settings" width="440"> <img src="website/src/img/dock.jpg" alt="The panel inside OBS" width="160"></p>

## Privacy

- No account. No tracking, on the website or in the app.
- Audio, video, chat and files never leave your laptop and phone.
- Mic Guard reads a sound level only. Nothing is recorded.
- If the app stops, OBS and your stream carry on.

The full [privacy policy](website/legal/privacy.md), [terms of use](website/legal/terms.md) and [open-source licences](website/legal/licenses.md) are also on the website.

## Progress

| | |
| --- | --- |
| **Building the free app** | **100%**: all 36 modules done (module 33 removed) ([docs/modules.md](docs/modules.md)) |
| **Tested on the owner's laptop and phone** | Early: the next big step |
| **Accounts and payments** | On hold by choice, after a free beta |

The plan has 7 stages: stage 1 of 7 (speed tests) is written and waiting for the owner's laptop; stage 2 (the first usable deck) is built. Picking up the project? Start with [docs/HANDOFF.md](docs/HANDOFF.md).

What's next:

1. Run the speed tests on the real laptop ([spikes/README.md](spikes/README.md)); results go in [spikes/RESULTS.md](spikes/RESULTS.md).
2. Fix what that testing finds, one version at a time.
3. A free beta.

## How it works

```
Phone: web page or Android app
        |  home Wi-Fi
        v
Laptop app (Python)  <-->  OBS Studio, your apps, Windows
```

Details: [docs/architecture.md](docs/architecture.md).

## Try it without OBS

```bash
python -m project_control --fake-obs
```

## Work on it from anywhere

This repo is set up for Claude Code in the cloud, so you can work on it from a browser or your phone:

1. Open [claude.ai/code](https://claude.ai/code) in a browser, or Claude Code in the Claude mobile or desktop app.
2. Pick **project-control** and start a session.
3. The session reads [CLAUDE.md](CLAUDE.md) for the project's rules and installs the Python packages by itself (`scripts/cloud-setup.sh`).

Cloud sessions run on Linux with no OBS, microphone or phone, so anything that needs real hardware gets tested on the Windows laptop.

## Checks

```bash
python -m pytest
```

```bash
ruff check . && ruff format --check .
```

The same checks run on GitHub for every push. The tests cover the OBS link, Mic Guard's logic and the three test scripts, all against a pretend OBS. They also guard the plan itself: links between docs, the timeline's sums, the words we don't use, a licence row for every package, and that tests can't reach the internet.

## Plan

| Doc | What's in it |
| --- | --- |
| [docs/product.md](docs/product.md) | What we're building, for whom, our promises, and what ships first |
| [docs/architecture.md](docs/architecture.md) | Parts, messages between phone and laptop, Mic Guard, settings file, security, speed targets |
| [docs/roadmap.md](docs/roadmap.md) | The 7 stages, days per stage, and what each stage must prove |
| [docs/business.md](docs/business.md) | Prices, fees, licences, running costs and distribution |
| [docs/brand.md](docs/brand.md) | The name, words we use, colours, type, voice and UI rules |
| [docs/legal-checklist.md](docs/legal-checklist.md) | What must be settled before the first sale; the licence of every package |
| [docs/decisions.md](docs/decisions.md) | What we decided and why, and what the owner still has to decide |
| [docs/design/system.md](docs/design/system.md) | The design system: guidelines, tokens, components, patterns |
| [docs/design/](docs/design/) | Wireframes and screens |
| [docs/README.md](docs/README.md) | Links to the blueprint, designs, deck and timeline sheet |

## Licence

Private and all rights reserved for now. Whether to make the source public is an open decision in [docs/decisions.md](docs/decisions.md); until it is made, the app uses no GPL or LGPL packages, so either choice stays possible.
