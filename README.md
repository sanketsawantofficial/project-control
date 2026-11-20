# KreZ Control

Turn a spare Android phone into a stream controller that works with OBS Studio. It builds itself from your OBS scenes, runs light on old laptops, and catches mistakes, like talking while your mic is muted, before your viewers do.

> The product is called KreZ Control ("Crazy Control"). In the code the name lives in one setting, `APP_NAME`, so renaming is a one-line change. The repository and the code folder still carry the old working name, Project Control; users never see that. The repo can be renamed on GitHub at any time, and old links keep working.

## Status

Picking up the project? Start with [docs/HANDOFF.md](docs/HANDOFF.md).

**Building has started.** Stage 1 of 7 is written and waiting to be run on the real laptop and phone: three small test scripts that prove the hardest parts before we build the rest. Steps for running them: [spikes/README.md](spikes/README.md).

The licence and pricing decisions are on hold until there is a working product; they are listed in [docs/decisions.md](docs/decisions.md).

The three tests:

1. Talk to OBS, reading its remote-control password by itself.
2. Serve a page to the phone over Wi-Fi and measure how fast a tap switches scenes, with a game running.
3. Mic Guard: warn when you talk while your mic is muted in OBS, using the level meter OBS already has.

Checklist: [docs/roadmap.md](docs/roadmap.md#stage-1-checklist). Results go in [spikes/RESULTS.md](spikes/RESULTS.md).

No OBS at hand? Every test also runs against a pretend OBS built into the project:

```bash
python -m spikes.tap_speed --fake-obs
```

## Download

The download page (once connected to Netlify, see [docs/website.md](docs/website.md)) has the Windows installer, the Android app and a 3-step guide. Until then: the repository's Releases page, "Latest test build".

## Try the app

The first usable deck is written. Steps: [docs/try-the-app.md](docs/try-the-app.md). Without OBS:

```bash
python -m project_control --fake-obs
```

## How it will work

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
