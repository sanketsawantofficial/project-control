# Roadmap

Free first: every feature is built and tested free, then licences and payments come after a free beta. Most likely about **110 working days at 2 hours a day** (94–138). Plan on about 130: estimates like this usually run over. Day counts per stage: [timeline.csv](timeline.csv).

**The rebuild (27 November 2026):** the product is being rebuilt from scratch on a new stack, step by step, in [rebuild.md](rebuild.md). The stages below still say what each part must prove.

| Stage | What gets built | Likely days | Done by day |
| --- | --- | --- | --- |
| 1. Test the risky parts | OBS link, phone page, tap speed, Mic Guard from OBS's meter (`spikes/`); start the slow waits | 5 | 5 |
| 2. First usable deck | Laptop app, phone page, all 8 key types, Panic on phone and laptop keyboard, Mic Guard, QR connect | 18 | 23: you stream with it |
| 3. Phone app and first testers | Android app, Windows installer through the Microsoft Store, 3–5 streamers using it | 20 | 43: others stream with it |
| 4. Stream helpers | Pre-stream check, full key editor, BRB page, recap, chat for one platform, starter sounds, USB | 30 | 73: free version done |
| 5. Free beta with real streamers | 20–30 streamers, fixing what they hit, measuring the proof below | 16 | 89 |
| 6. Licences and payments | Payment provider, licence keys with no login, Pro unlock, legal pages | 12 | 101 |
| 7. Launch | Website with a live demo, docs, public store listings, Hindi and Spanish | 9 | 110: paid launch |

## Start early: waits that can't be rushed

These take calendar time, not work. Start each one early and it finishes in the background.

| Wait | How long | Start it in |
| --- | --- | --- |
| Name: search, then a trademark lawyer's view | 1–3 weeks | Stage 1 |
| Microsoft developer account (free, ID check) | Days | Stage 1 |
| Google Play developer account ($25, identity check) | Days | Stage 2 |
| Google Play closed test: 12 testers for 14 days in a row | 14 days plus review | First week of stage 3, so it runs during stage 4 |
| Microsoft Store review of the first build | Days | End of stage 3 |
| YouTube sign-in approval and extra quota, only if YouTube chat is picked | 2–6 weeks | Start of stage 4 |
| Payment provider approval | Days to weeks | During stage 5 |

Reserve the app name in the Microsoft Store only when the first build is close: an unused reservation runs out after three months.

## What each stage must prove

A plan is a list of guesses. Each stage ends by testing its riskiest one. If the answer is no, we stop and rethink before building more.

| Stage | The guess | Proof |
| --- | --- | --- |
| 1 | An old phone on home Wi-Fi is fast enough, and OBS's meter works for Mic Guard | The numbers in `spikes/RESULTS.md` meet the targets |
| 2 | You can run a whole stream from the phone | 3 full streams with no missed or double taps; Mic Guard catches 20 of 20; the app reconnects by itself after Wi-Fi drops and after OBS restarts |
| 3 | A beginner can set it up alone | 3 of the first 5 testers reach their first key press within 3 minutes, with nobody helping |
| 4 | The helpers are worth having | Testers use the pre-stream check and the BRB page without being asked |
| 5 | People keep using it, and some would pay | At least half of the beta streamers still use it in week 3, and at least 5 say they would pay |
| 6 | Paying is painless | 5 test purchases and refunds work from start to finish |
| 7 | Our claims hold in public | Every number on the website has a measurement behind it |

## Stage 1 checklist

The three scripts are written and pass their tests against a pretend OBS. What is left needs the real laptop and phone; the steps are in [spikes/README.md](../spikes/RESULTS.md).

- [ ] Fill in "Your setup" in `spikes/RESULTS.md`: laptop, phone, OBS version, where you stream
- [ ] Install Python 3.13 on the laptop (3.14 also works; newer versions don't yet); turn on OBS's WebSocket server (Tools menu)
- [ ] Test 1: connect to OBS, reading the password from OBS's own settings; list scenes; switch scene from the keyboard
- [ ] Test 2: serve the phone page; open it on the Asus phone by scanning the QR code; note whether Windows Firewall asked
- [ ] Test 2: log 50 taps from phone to OBS reply, once with the laptop idle and once with a game and a recording running
- [ ] Test 2: check whether a silent looping video keeps the phone screen on
- [ ] Test 3: read the mic level from OBS's meter while the OBS mic is muted; warn after 3 s of talking; 20 tries, then 20 minutes of fan and keyboard noise
- [ ] Write the results in `spikes/RESULTS.md`
- [ ] Start the waits: name search, Microsoft developer account

## Release cycle

Two-week loops: plan → build → test on real hardware → beta release → dogfood stream → 15-minute retro.

- **Every change** runs automatic checks (linting, tests) in GitHub Actions and goes in through a pull request. The tests run with the internet blocked, so the app can't start phoning home without a test failing.
- **Channels:** you, from source → beta testers (a Microsoft Store flight and the Google Play closed test) → everyone, rolled out 10% → 50% → 100%.
- **Gates before a release goes to everyone:** the speed targets in [architecture.md](architecture.md#speed-targets) met on the old laptop and phone; a 3-hour session with no crash and no memory growth; zero open serious bugs; no new crash group in the Store and Play health reports; the previous version ready to restore.
- **Counting without tracking:** the stores report totals (installs, crashes), and beta testers tell us the rest. The app itself sends nothing.
- **Version numbers:** MAJOR.MINOR.PATCH. Codenames for milestones: Cue, Tally, Rundown, On Air, Encore, Prime Time.

## Later, if real users ask

An OBS plugin, Bluetooth backup, Kick, an iPhone app, a Mac app, a marketplace for layouts and sounds, a team mode for mods, AI helpers that use the streamer's own key.
