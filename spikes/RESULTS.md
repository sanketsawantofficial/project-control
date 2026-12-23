# Stage 1 results

The measurements behind every number we quote. Tests 2 and 3 use the test report built into the apps (Settings › Test report on the PC, plan 8.14): copy it and paste it here, or send it to Claude. The stage 1 test scripts left with the Python app (3 December 2026); Git history keeps them. Write the real numbers, even the bad ones: this file decides what we build next, and it is the proof behind every number we later quote in public.

## Your setup

| Question | Answer |
| --- | --- |
| Laptop: model, processor, memory, graphics | |
| Windows version (Settings › System › About) | |
| OBS Studio version, and how it was installed (installer, Steam, Microsoft Store, portable) | 33.0.3 (from the PC app's log, 11 December 2026); how it was installed: not yet said |
| Phone model | ASUS_X00TD (the old Asus); a second phone, OnePlus CPH2447, was paired too (from the PC app's Phones list, 11 December 2026) |
| Android version (Settings › About phone) | |
| Chrome version on the phone (Chrome › Settings › About Chrome) | |
| Where you stream: Twitch, YouTube or both. Twitch Affiliate yet? | |
| Do you use a webcam? | |
| Wi-Fi: your own router, or a shared, hostel or guest network? 2.4 GHz or 5 GHz? | |

## Test 1: OBS link

| Check | Result |
| --- | --- |
| Where OBS's settings file was found | |
| Password read without typing it (yes or no) | |
| Scenes listed correctly (yes or no) | |
| Scene switched from the keyboard (yes or no) | |
| Anything odd | |

## Test 2: tap speed and Panic (the rebuilt apps)

Turn on Settings › Test report on the PC first. The phone times each tap from your touch to OBS's answer; the PC times Panic and checks its own CPU and memory every 10 seconds. Nothing leaves the PC. After each run, press Copy report and paste it below (or send it to Claude). Press Start again between the two runs.

**Run 1: laptop idle.** OBS open, not live. 50 taps on a scene key, then Panic 5 times (Undo after each).

| Check | Result |
| --- | --- |
| Taps timed | |
| Tap to OBS, the middle tap (ms) | |
| Tap to OBS, 95 in 100 are faster than this (ms) | |
| Panic until all hidden, the middle and the slowest (ms) | |
| This app's CPU, the middle and the highest (% of the whole PC) | |
| This app's memory, the highest (MB) | |
| Phone reconnects | |

**Run 2: a game and recording running.** The same 50 taps and 5 Panics.

| Check | Result |
| --- | --- |
| Taps timed | |
| Tap to OBS, the middle tap (ms) | |
| Tap to OBS, 95 in 100 are faster than this (ms) | |
| Panic until all hidden, the middle and the slowest (ms) | |
| This app's CPU, the middle and the highest (% of the whole PC) | |
| This app's memory, the highest (MB) | |
| Phone reconnects | |

By hand:

| Check | Result |
| --- | --- |
| Did Windows Firewall ask? What did you click? | |
| Windows network type (Private or Public) | |
| Missed or double taps | |

Targets (CLAUDE.md): the middle tap under 150 ms and the 95th-fastest under 300 ms, with the game running; Panic all hidden under 300 ms; this app under 2% CPU and 100 MB while streaming.

## Test 3: Mic Guard

Test report on. Mute the mic **in OBS** first: only a muted mic can raise "talking while muted".

| Check | Result |
| --- | --- |
| Mic Guard warnings | |
| Mic Guard warnings dismissed (I meant it, Pause) | |
| 20 tries of talking while muted: how many were caught | |
| Seconds from starting to talk to the warning | |
| 20 minutes of fan and keyboard noise, mic muted in OBS: how many false alarms | |
| With OBS closed and a call open (Zoom, Meet): did talking while muted in the call warn? | |

Targets: 20 of 20 caught, a warning within 4 seconds, no false alarms.

## Verdict

| Question | Answer |
| --- | --- |
| Is the old phone on this Wi-Fi fast enough? | |
| Can Mic Guard use OBS's meter? | |
| What surprised us | |
| What changes in the plan because of this | |

## Website: the home page's first screen (cloud measurement, 13 December 2026)

Measured in a cloud session with Chromium, not on a real phone: a 390 × 844 window, the CPU slowed 4 times, the network held to 1.6 Mbps down with 150 ms latency. The page with its pictures and the phone lying sideways in the hero (plan 3.7).

| What | Result |
| --- | --- |
| First paint (first contentful paint) | 856 ms |
| Largest picture painted (largest contentful paint) | 1.6 s |
| Everything the first screen loads | 254 KB (target: under 300 KB) |

Still to measure on the owner's Asus with Chrome, as the rule asks; until then no number from here goes on a page.
