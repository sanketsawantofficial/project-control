# Project Control (working name)

Turn a spare Android phone into a stream deck for OBS. It sets itself up in about two minutes, runs light on old laptops, and catches mistakes, like talking while your mic is muted, before your viewers do.

> The product name isn't final (the current favourite is "Deckhand", pending a trademark check). In the code the name will live in one setting, `APP_NAME`, so renaming is a one-line change. This repo can be renamed on GitHub at any time; old links keep working.

## Status

**Planning done, code not started.** Next is stage 1 of 7: three small test scripts that prove the hardest parts work on real hardware before we build the app:

1. Talk to OBS, reading its remote-control password by itself.
2. Serve a page to the phone over Wi-Fi and measure how fast a tap switches scenes.
3. Mic Guard: warn when you talk while your mic is muted in OBS.

Checklist: [docs/roadmap.md](docs/roadmap.md#stage-1-checklist).

## How it will work

```
Phone (plain web page)  <-- Wi-Fi or USB -->  Laptop app (Python)  <-->  OBS + Windows
                                                    |
                                     later, Pro only: licence check (cloud)
```

Your stream, audio and chat never leave your own laptop and phone. Details: [docs/architecture.md](docs/architecture.md).

## Work on it from anywhere

This repo is set up for Claude Code in the cloud, so you can work on it from a browser or your phone:

1. Open [claude.ai/code](https://claude.ai/code) in a browser, or Claude Code in the Claude mobile or desktop app.
2. Pick **project-control** and start a session.
3. The session reads [CLAUDE.md](CLAUDE.md) for the project's rules and installs the Python packages by itself (`scripts/cloud-setup.sh`).

Cloud sessions run on Linux with no OBS, microphone or phone, so anything that needs real hardware gets tested on the Windows laptop.

## Plan

| Doc | What's in it |
| --- | --- |
| [docs/product.md](docs/product.md) | What we're building, for whom, and what ships first |
| [docs/architecture.md](docs/architecture.md) | Parts, messages between phone and laptop, settings file, security, speed targets |
| [docs/roadmap.md](docs/roadmap.md) | The 7 stages, days per stage, and how each release gets tested |
| [docs/business.md](docs/business.md) | Prices, fees, licences, running costs and distribution |
| [docs/brand.md](docs/brand.md) | Colours, type, voice and UI rules for every screen |
| [docs/legal-checklist.md](docs/legal-checklist.md) | What must be settled before the first sale |
| [docs/design/](docs/design/) | Screenshots of the current screens |
| [docs/README.md](docs/README.md) | Links to the full living plan, designs, deck and timeline |

## Licence

Private and all rights reserved for now. The OBS plugin, when it comes, will live in its own public repository under the GPL, as OBS requires.
