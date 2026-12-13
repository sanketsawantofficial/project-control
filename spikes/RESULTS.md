# Stage 1 results

The measurements behind every number we quote. The stage 1 test scripts left with the Python app (3 December 2026); Git history keeps them. Each test prints a RESULTS block: paste it to Claude, or copy its numbers here. Write the real numbers, even the bad ones: this file decides what we build next, and it is the proof behind every number we later quote in public.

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

## Test 2: phone page and tap speed

| Check | Result |
| --- | --- |
| Did Windows Firewall ask? What did you click? | |
| Windows network type (Private or Public) | |
| Did the phone's normal camera open the QR code? | |
| Seconds for the page to open | |
| 50 taps, laptop idle: the middle tap, and the 3rd slowest (ms) | |
| 50 taps, game and recording running: the middle tap, and the 3rd slowest (ms) | |
| Missed or double taps | |
| Did a silent looping video keep the screen on? | |
| Test script's CPU and memory in Task Manager | |

Targets: the middle tap under 150 ms, the 3rd slowest under 300 ms, with the game running.

## Test 3: Mic Guard

| Check | Result |
| --- | --- |
| Does OBS's meter show a level while the mic is muted? (yes or no) | |
| Level in a quiet room, and while talking (dB) | |
| 20 tries of talking while muted: how many were caught | |
| Seconds from starting to talk to the warning | |
| 20 minutes of fan and keyboard noise: how many false alarms | |
| Test script's CPU while reading the meter | |
| Only if OBS's meter failed: did Windows' own meter work? | |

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
