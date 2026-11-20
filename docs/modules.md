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
| 2 | Pairing: QR code or typed code | Done | Draft | Done | Done | — |
| 3 | Phone deck screen | Done | Draft | Done | Done | — |
| 4 | Phone bar: Mic, Undo, Panic | Done | Draft | Done | Done | — |
| 5 | Mic Guard: alert, silent mic, Check my mic | Done | Draft | Done | Done | — |
| 6 | Laptop Setup page | Done | Draft | Draft | Done | — |
| 7 | OBS panel (Custom Browser Dock) | Done | Draft | Draft | Done | — |
| 8 | Tray icon and Panic shortcut (Windows) | Done | n/a | Done | Done | — |
| 9 | Windows installer and zip | Done | n/a | Done | Done | — |
| 10 | Android app | Done | Draft | Draft | Done | — |
| 11 | Download website | Done | Done | Done | Done | — |
| 12 | Key editor on the laptop | Draft | — | — | — | — |
| 13 | First-run tour | Draft | — | — | — | — |
| 14 | Pre-stream check | Draft | — | — | — | — |

Modules 2 to 7 and 10 were written before this way of working, so their design and doc are drafts. Each gets a proper design pass before more is added to it.

Next, in order: owner tries 1 to 11 → design pass on 3 and 4 (the screens used most) → 12 → 13 → 14.

## Branches

- `main`: what the owner can download. Always working.
- `develop`: the one working branch. Each module is a short branch off it, named after the module, like `module/key-editor`, merged back through a pull request and then deleted.
- Old branches are deleted once merged.

## Module 11: download website

**Basics.** One page where anyone can download the Windows app and the Android app and learn to set them up in a few minutes. Hosted on Netlify from this repository. It works when a stranger with an old laptop gets from the page to a working deck without help.

**Design.** Dark, in the brand colours, phone-friendly. From top to bottom:

1. The logo, the name and one line: what it is and that it works with OBS Studio.
2. Download buttons. The one for the visitor's device comes first (Windows on a PC, Android on a phone). Each shows what it is for and its size.
3. "Set up in 3 steps": laptop, phone, OBS panel (optional).
4. What it does: the deck, Panic and Undo, Mic Guard, the OBS panel. Words only; no numbers we haven't measured.
5. Privacy in one line: no account, no tracking, nothing leaves your laptop and phone.
6. "Something not working?": the common fixes, folded until opened.
7. Footer: test build notice, not made by the OBS Project.

**Doc.**

- The page is built by `website/build.py`, which fills in the name and version from `project_control/__init__.py` and writes `website/public/`.
- Downloads come from the GitHub release "Latest test build". The repository is private, so the build fetches the files with a read-only token (Netlify setting `GITHUB_TOKEN`) and Netlify serves them itself. Without a token, the buttons link to the GitHub release, which works only once the repository is public.
- After each release, GitHub Actions asks Netlify to rebuild (setting `NETLIFY_BUILD_HOOK`), so the page always has the newest files.
- No analytics, no cookies, no outside fonts or scripts. Security headers in `netlify.toml`.
- Owner's setup steps: [website.md](website.md).
