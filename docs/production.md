# Before production

What the apps still need before real users get them (plan 8.6, 12 December 2026). Each row is **Done**, **Missing** (code or docs work we can do now) or **Owner** (needs the laptop, the phone or a person). Licences, payments, accounts, store accounts and name searches are stage 6 items and wait; see [roadmap.md](roadmap.md).

## Proof on real hardware

Nothing here may go on a screen or the website until it is measured ([RESULTS.md](../spikes/RESULTS.md) is still empty).

| Item | Target | State |
| --- | --- | --- |
| Tap to OBS action | Half under 150 ms, 95 of 100 under 300 ms | Owner (plan 8.5) |
| Panic to fully hidden | Under 300 ms, every time | Owner (plan 8.5) |
| PC app CPU while streaming | Under 2% of the whole CPU | Owner (plan 8.5); 1.10% of one core on the Linux build computer |
| PC app memory | Under 100 MB and not growing over 3 hours | Owner (plan 8.5) |
| Mic Guard | Alert within 4 s; no false alarm in 20 minutes of noise | Owner |
| First run | First key press within 3 minutes for 8 of 10 new people | Owner (stage 3 testers) |
| Small phones and the panel inside OBS | Look right on the Asus and at 220 px | Owner (plan 8.4) |
| Reconnects | After Wi-Fi drops and after OBS restarts, by itself | Owner (stage 2 proof: 3 full streams) |

## The apps

| Item | State |
| --- | --- |
| Settings saved safely (new file swapped in, broken file kept, newer file left alone) | Done |
| Every phone message signed, numbered and tested with hostile values | Done |
| First run on the PC, welcome on the phone, first-time tips on each page | Done (0.72.0) |
| Pop-ups, panels, states, corners and spacing on one set of rules ([style guide](design/system.md)) | Done (0.72.0) |
| Hindi on the phone | Done; Spanish waits for stage 7 |
| Every package's licence listed ([legal-checklist.md](legal-checklist.md)) and shown on the website | Done |
| Crash reports, opt-in only | Missing: nothing is collected today, which is safe; an opt-in report needs a place to send it (stage 6) |
| Check for updates | Done: the setting exists; it reads the public download page only |
| Signed Windows installer (SmartScreen warns on unsigned files) | Missing: needs a code-signing certificate or the Microsoft Store (stage 3 wait) |
| Signed Android app with our own release key kept in GitHub secrets | Missing: the build is signed with a test key today |
| Screen reader pass on both apps (TalkBack, Narrator) | Owner: a 20-minute walk-through on the Asus and the laptop |
| A demo mode so store reviewers can try the phone app without a PC | Done ("See a sample deck first") |

## The website

| Item | State |
| --- | --- |
| Download page serves the newest build from `main` | Done |
| Privacy policy, terms, security.txt, licences page, Slint badge | Done |
| Only measured numbers on the site | Done: the site shows none yet |
| "Works with OBS Studio" wording, no Elgato's "Stream Deck" in our name | Done (checked by `npm test`) |

## Order

1. Owner: try 0.72.0 (`docs/try-the-app.md`) and fill in RESULTS.md (8.2, 8.4, 8.5).
2. Fix what those find.
3. Release key for Android, then the Windows signing route, before any tester outside the owner.
4. Stage 3: 3 to 5 testers; the first-run proof.
