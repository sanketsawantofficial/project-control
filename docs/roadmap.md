# Roadmap

Free first: every feature is built and tested free, then login and payments come after a free beta. Most likely about **120 days at 2 hours a day** (110–141), or 63–82 days at 5–6 hours a day. Day counts per stage: [timeline.csv](timeline.csv).

| Stage | What gets built | Likely days | Done by day |
| --- | --- | --- | --- |
| 1. Test the risky parts | OBS link, phone page, tap speed, mic level (`spikes/`) | 4 | 4 |
| 2. First usable deck | Laptop app, phone page, all keys, Panic, Mic Guard, QR connect | 17 | 21: you stream with it |
| 3. Co-pilot features | Pre-stream check, BRB page, recap, Twitch, editor, installer | 27 | 48 |
| 4. OBS plugin and Android app | Plugin with QR inside OBS; USB, Bluetooth backup, screen stays on | 32 | 80: free version done |
| 5. Free beta with real streamers | Testing and fixing bugs | 16 | 96 |
| 6. Login and payments | Accounts, licences, payment provider, Pro screen, legal pages | 16 | 112 |
| 7. Launch | Website, docs, store listings, Hindi and Spanish | 8 | 120: paid launch |

**Waits that can't be rushed:** a Google Play closed test (12 testers for 14 days), 2–3 weeks of beta streams, payment provider approval, Microsoft Store review.

## Stage 1 checklist

- [ ] Install Python 3.12 on the laptop; turn on OBS's WebSocket server (Tools menu)
- [ ] Test 1: connect to OBS, list scenes, switch scene from the keyboard
- [ ] Test 2: serve the phone page; open it on the Asus phone by scanning the QR code
- [ ] Test 2: log 50 taps from phone to OBS reply
- [ ] Test 3: read the mic level and warn while the OBS mic is muted
- [ ] Write the results in `spikes/RESULTS.md`: speed, CPU, phone model, Android and Chrome versions

## Release cycle

Two-week loops: plan → build → test on real hardware → beta release → dogfood stream → 15-minute retro.

- **Every change** runs automatic checks (linting, tests) in GitHub Actions and goes in through a pull request.
- **Channels:** nightly (you) → beta (testers) → stable (everyone), rolled out 10% → 50% → 100%.
- **Gates before stable:** tap under 150 ms, Panic under 300 ms, app under 2% CPU and 100 MB, 99.5% crash-free sessions, zero serious bugs, rollback ready.
- **Version numbers:** MAJOR.MINOR.PATCH. Codenames for milestones: Cue, Tally, Rundown, On Air, Encore, Prime Time.
