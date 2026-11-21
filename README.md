# KreZ Control

**Website and downloads: [krez-control.netlify.app](https://krez-control.netlify.app/)**

Your phone, as a control deck for streaming and work. A Windows app, a phone page and an Android app: big keys on any Android phone (even an old one) for OBS Studio scenes, meetings, shortcuts, apps and websites, with a safety net that catches mistakes, like talking while your mic is muted, before anyone hears.

> The product is called KreZ Control ("Crazy Control"). In the code the name lives in one setting, `APP_NAME`. The repository and the code folder still carry the old working name, Project Control; users never see that.

## Download

Everything is on the website, [krez-control.netlify.app](https://krez-control.netlify.app/):

- **Windows app** (Windows 10 or 11): installer, or a zip that needs no install.
- **Android app** (optional, Android 5+): the deck full screen, a stronger buzz, its own QR scanner.
- **Docs**: how to set it up and use every part, on the same site.

Each change is built by GitHub and published as the "Latest test build"; the website always serves the newest one. Every update raises the version number (now 0.5.0).

## What it does today

| Area | What you get |
| --- | --- |
| Streaming (with OBS Studio) | A key for every scene, built from your OBS by itself; mic, camera, clips, recording, volume, filters, Studio Mode, virtual camera, chapters; vertical streams (Aitum Vertical plugin) |
| Live chat | Twitch chat on the phone with no account (read the way anyone can watch it); YouTube's own chat page one tap away |
| Safety, free forever | Panic and Undo (also Ctrl+Alt+P / Ctrl+Alt+U); Mic Guard (talking while muted, a silent mic); a check before you go live |
| Work, no OBS needed | Shortcuts, typed text, apps, websites, folders and files, media keys, Windows' own mic mute for every app; Teams, Zoom, Meet, Slack, PowerPoint and Discord keys |
| Decks | A deck for each job (streaming, meetings, work, everyday, presenting, gaming, editing), pages, folders, keys with several steps, two-way keys, a bottom bar with your two favourite keys, decks that switch by themselves (front app, working hours, going live), saving decks to files |
| Your phone, your way | Large, medium, small or list keys, bigger text, Panic on the left or right, high contrast, colours and icons per key |
| The laptop app | Its own window, a first-run tour, a deck editor with drag and drop, Settings (OBS on or off, quit, start over) |
| Privacy | No account, no tracking. Audio, video, chat and files never leave your laptop and phone |

## Progress

**Building the free app: 100%.** All 29 modules in [docs/modules.md](docs/modules.md) are done in all four steps: basics, design, doc and code.
**Tried on the owner's own laptop and phone: early.** Everything passes the automatic tests here (against a stand-in OBS and a real Chromium), but the Windows-only parts and the speed tests still need a run on the real hardware.

What's left, in order:

1. **On the owner's laptop and phone:** the speed tests ([spikes/README.md](spikes/README.md)), Mic Guard with a real mic, the app window, mic everywhere, working hours, the editing keys in each app. Numbers go in [spikes/RESULTS.md](spikes/RESULTS.md), and only then onto the website.
2. **Fixes from that testing**, each released as a new version.
3. **Later, on hold by choice:** store listings, accounts and payments (stage 6, after a free beta). See [docs/roadmap.md](docs/roadmap.md) and [docs/decisions.md](docs/decisions.md).

The plan has 7 stages: stage 1 of 7 (speed tests) is written and waiting for the owner's laptop; stage 2 (the first usable deck) is built. Picking up the project? Start with [docs/HANDOFF.md](docs/HANDOFF.md).

## Try it without OBS

```bash
python -m project_control --fake-obs
```

The stage 1 speed tests also run against the stand-in:

```bash
python -m spikes.tap_speed --fake-obs
```

## How it works

```
Phone: web page (no install)   or   Android app (same screens, more reliable)
              |  Wi-Fi, or a USB cable later
              v
Laptop app (Python)  <-->  OBS Studio + Windows
```

Your stream, audio and chat never leave your own laptop and phone. If our app stops, OBS keeps streaming. Details: [docs/architecture.md](docs/architecture.md).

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
| [docs/design/](docs/design/) | Screenshots of the current screens |
| [docs/README.md](docs/README.md) | Links to the blueprint, designs, deck and timeline sheet |

## Licence

Private and all rights reserved for now. Whether to make the source public is an open decision in [docs/decisions.md](docs/decisions.md); until it is made, the app uses no GPL or LGPL packages, so either choice stays possible.
