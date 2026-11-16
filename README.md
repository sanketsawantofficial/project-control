# Project Control (working name)

Turn a spare Android phone into a stream controller that works with OBS Studio. It builds itself from your OBS scenes, runs light on old laptops, and catches mistakes, like talking while your mic is muted, before your viewers do.

> The product name isn't final. "Deckhand" was the favourite, but it is already a registered software trademark in the US, so the name is an open decision: see [docs/decisions.md](docs/decisions.md). In the code the name will live in one setting, `APP_NAME`, so renaming is a one-line change. This repo can be renamed on GitHub at any time; old links keep working.

## Status

**Planning done, code not started.** The whole plan was reviewed on 15 November 2026; what changed and what is still open is in [docs/decisions.md](docs/decisions.md).

Next is stage 1 of 7: three small test scripts that prove the hardest parts work on real hardware before we build the app:

1. Talk to OBS, reading its remote-control password by itself.
2. Serve a page to the phone over Wi-Fi and measure how fast a tap switches scenes, with a game running.
3. Mic Guard: warn when you talk while your mic is muted in OBS, using the level meter OBS already has.

Checklist: [docs/roadmap.md](docs/roadmap.md#stage-1-checklist). Results go in [spikes/RESULTS.md](spikes/RESULTS.md).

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

The same checks run on GitHub for every pull request. Today the tests guard the plan itself: links between docs, the timeline's sums, the words we don't use, a licence row for every package, and that tests can't reach the internet.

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
