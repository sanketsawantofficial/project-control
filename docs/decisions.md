# Decisions

A short log of what we decided and why, newest first. When a decision changes, add a line here and update the matching doc in the same pull request.

## 15 November 2026: full review of the plan

Every doc, every screen and the timeline sheet were checked, and each claim was tested against today's facts. The plan was sound. Five findings changed it.

### What we found

1. **A library in our list would have forced the whole app to be open source.** `obsws-python` is GPL-3.0-only ([PyPI](https://pypi.org/project/obsws-python/)); shipping it inside a closed app isn't allowed. `pynput` and `pystray` are LGPL, which is awkward inside a Store package. All three are replaced.
2. **"Deckhand" is taken for software in the US.** DECKHAND is a registered trademark in classes 9 and 42, owned by Real Time Data Pty Ltd, who sell an app called [Deckhand Pro](https://apps.apple.com/app/deckhand-pro/id1494982202). This comes from a [trademark database](https://markinton.com/trademark/deckhand-88914917) (registration 6629861); confirm it on the USPTO's own search before acting. The three backup names each showed existing uses too.
3. **Mic Guard doesn't need the microphone.** OBS already reports a mic's level while it is muted ([OBS source](https://github.com/obsproject/obs-websocket/blob/master/src/utils/Obs_VolumeMeter.cpp), lines 78–89). We read that number, so the app never opens the mic, and no OBS plugin is needed for it.
4. **Real streamers came too late.** The old plan built for 80 days before anyone else touched it. The 14-day Google Play test and the store reviews were also left to the end, where they would have blocked the launch.
5. **Some promises contradicted each other.** "Never stream muted" and "safety stays free", yet the silent-mic warning was Pro. "No tracking", yet two release gates needed tracking. Mic Guard was "within 1 second" in one doc and "3 seconds" on the screens.

### What changed

| What | Before | Now | Why |
| --- | --- | --- | --- |
| OBS library | obsws-python | Our own small client on aiohttp | Finding 1; also one less dependency |
| Shortcuts and music keys | pynput | Direct Windows calls that only send keys | Finding 1; pynput can watch every key press, which we promise never to do |
| Tray icon | pystray | Our own small wrapper | Finding 1 |
| Mic Guard's source | The Windows microphone | OBS's own meter; Windows' meter as fallback | Finding 3 |
| Silent-mic warning | Pro | Free | It is safety |
| Mic Guard timing | Within 1 s | After about 3 s of steady talking; no false alarm in 20 minutes of noise | A cough isn't talking; false alarms get safety features switched off |
| Phone app | A "helper" in stage 4 | A real Android app in stage 3, with the same screens | The owner asked for app support; it fixes screen-off, typing addresses and shared Wi-Fi |
| First outside testers | Day 81 | 3–5 streamers by day 43 | Finding 4 |
| Slow waits | At the end | Started early, running in the background | Finding 4 |
| OBS plugin | Stage 4 | Later, only if people get stuck | Its three benefits now come without it; C++ upkeep for every OBS release |
| Bluetooth backup | Stage 4 | Dropped | Android 9+ only, sends keys blind. Panic on the laptop keyboard and USB cover the need |
| Panic | Phone only | Phone, tray and a laptop keyboard shortcut | Safety can't depend on Wi-Fi |
| Login | Email login and our own licence server | Licence keys, no login at all | Less to build, no personal data held |
| Testers' download | A zip from this private repository | A private Microsoft Store link | Testers can't reach a private repository; unsigned downloads trigger Windows warnings |
| Security | Pairing code | Signed presses; the phone can't create keys that run programs; editor reachable from the laptop only | Other people on shared Wi-Fi, and web pages in a browser |
| Messages | No version, no reply to a press | Version, a reply to every press, state only on change | "Never guess"; fewer messages on old phones |
| Release gates | 99.5% crash-free sessions | Store and Play health reports, a 3-hour soak test | Finding 5 |
| Speed target | Under 150 ms | Half under 150 ms, 95 of 100 under 300 ms, with a game running | An idle laptop hides the problem |
| First run | "Under 2 minutes" | Gate: 8 of 10 new people within 3 minutes; aim 2 | Say only what we measure |
| OBS version | 28 or newer | 30 or newer | We test 30, 31 and 32 |
| Words | "stream deck", "co-pilot" for our product | "stream controller", "deck", "safety net" | One is Corsair's trademark, the other suggests Microsoft's AI |
| Kick | Pro feature | Later | Kick's official chat events need a public server, which would break our privacy promise |
| Money maths | Kept 86–93% of a sale | 70–80% in India and Europe once tax is inside the price | Prices must include tax there |
| Estimate | 120 days (110–141) | 110 days (94–138); plan on 130 | Plugin, Bluetooth and login removed; early testers and the Store added |

Stale facts corrected: Android developer verification has started (30 September 2026); Lemon Squeezy is being folded into Stripe; the rupee is near ₹94 to the dollar, not ₹88.

### Open: the owner decides

| Decision | Recommendation | Decide by |
| --- | --- | --- |
| The name | Pause "Deckhand". List ten new candidates, run the five checks in [brand.md](brand.md#name), take the best two to a trademark lawyer. If Deckhand survives the lawyer, the paid plan still can't be called "Deckhand Pro" | Start of stage 3 |
| Public source or closed | Make the source public before the public beta. It is the strongest proof of the privacy promises, and Python code can be read by anyone anyway. Choose between GPL (true open source) and a fair-source licence that forbids reselling. Until then we use no GPL or LGPL packages, so both doors stay open | Start of stage 5 |
| Licence keys | Keys we sign ourselves: they work offline forever and survive a change of payment provider, at the cost of not being able to cancel a refunded key. The simpler choice is the provider's own keys with a 30-day offline limit | Start of stage 6 |
| Yearly plan | Launch with pay-once only. It removes renewals, expiry and failed-payment handling, and repeat payments are awkward in India. Add yearly later if buyers ask | Start of stage 6 |
| A continuity promise | Adopt it: "If we ever stop, your deck keeps working: the free app never needs our servers, and we will publish the source." | Before selling Pro |
| First chat platform | Ask the first testers where they stream. In India that is usually YouTube, which needs approval and quota that take weeks | Start of stage 4 |
| iPhone app | Not yet. It needs a Mac and $99 a year. The web page works in Safari | After launch |
| Your setup | The eight questions in the blueprint were never recorded here. Fill in "Your setup" in `spikes/RESULTS.md` | Stage 1 |

### Checked and kept

Python and asyncio; plain HTML with no build step; one settings file; QR pairing; Panic with Undo; hold-to-end stream; editing as its own mode; the colour meanings and the tally dot (every text pair passes contrast); the free-forever safety rule; the merchant-of-record approach; India pricing; two-week loops.
