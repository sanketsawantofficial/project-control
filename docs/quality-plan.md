# The quality plan (13 December 2026)

From the rating of both apps on 13 December (PC 4.1, phone 3.7 out of 10). The owner said yes to it on 13 December ("continue on this and do all things one by one"), W2 included. Each row here is also a row in [plan.md](plan.md); this file holds the reasons and the done-when checks.

**Goal:** both apps work as promised, proven on the owner's laptop and Asus. Today they score 4.1 (PC) and 3.7 (phone). They are well built (7.0 and 6.4) but barely proven (2.7 and 2.3). Proof counts double in the score, and only the owner's hardware can supply it. So this plan does two things first: it makes the owner's testing short and cheap, and it fixes what would spoil that testing.

## 1. What the checks found

| Question | Answer | What it means for the plan |
|---|---|---|
| Does OBS still report a muted mic's level? (Mic Guard depends on it) | **Yes, by OBS's own source.** obs-websocket's meter (`Obs_VolumeMeter.cpp`) sends three numbers per channel. When an input is muted, the first two drop to zero, but the third (the input peak) does not. Mic Guard reads exactly that third number (`micguard.rs`, `input_peak_db`) | The idea is sound. Still to measure on the laptop: how often Mic Guard catches you, how fast, and how often it warns when you aren't talking |
| Can the owner time taps and Panic by hand? | **No.** The targets need about 50 ms accuracy. The app times only its ping between PC and phone. `RESULTS.md` tests 2 and 3 were written for the stage 1 test scripts, which left the repo on 3 December | A timer built into the app must ship before the owner's test sittings (8.14) |
| Can real OBS run on a cloud computer? | **Partly checked.** Ubuntu's OBS 30.0.2 package is available here, and it includes obs-websocket (`obs-websocket.so` is in it). GitHub's Linux computer runs the same Ubuntu release. Starting OBS with no screen attached has not been tried | 8.15 first tries starting OBS on a virtual screen. If that fails, the owner's one-click OBS check (9.8) covers the same ground |
| Can a test set the window's width? | **Yes.** `walk.rs` already sets 1280 × 800 | A layout check at 1280, 1366, 1536, 1920 and 2560 wide catches bugs like the overlap at 1920 (6.98) |
| What does GitHub's Windows computer run today? | It builds, installs, starts and removes the app, but runs only the core's tests | It can run every part's tests, plus the real Windows calls that need no sound device (8.16). Mic mute stays an owner test, because that computer has no microphone |
| Is the phone's release key ready? | The code is done (8.8). Only the owner can make the key, because secrets never pass through chat | 5 minutes of the owner's time. Then the phone app is uninstalled and paired again, once |
| Are the phone's 11 plain window icons the app's fault? | **No, the picture script's.** `PhoneShots.kt` names icons the phone doesn't have ("screen", "volume", "type", "live", "door", "clip"), and plain ones ("window", "app") where a real icon exists. The phone draws its plain app icon for any name it doesn't know. All 80 icons the PC's actions use are in the phone's set of 150 | The fix goes in the pictures (8.19), not the app. The rating's phone Icons score (4) was too low on this point. Its other two faults stand: main keys show only an icon, and ✓ ▲ ▼ are typed as text. The overall scores don't change at one decimal |
| Who chose "V:" in front of vertical keys? | The owner, on 11 December (`editor.rs`) | It stays. The rating counted it as a fault; this plan doesn't change it |

## 2. Why this order

Same formula as the rating: Today = (Built + 2 × Proven) ÷ 3.

| After | Built | Proven | Today |
|---|---|---|---|
| Now | 7.0 / 6.4 | 2.7 / 2.3 | 4.1 / 3.7 |
| Claude's work only (Built to about 8) | 8 / 8 | 2.7 / 2.3 | 4.4 / 4.2 |
| Plus the owner's tests passing (Proven about 6) | 8 / 8 | 6 / 6 | 6.7 / 6.7 |
| The most this plan can reach | about 8.5 | about 7 | about 7.5 |

Going above 7.5 needs a signed Windows installer and a store listing. Those are stage 3 and stage 6 items, outside this plan. Claude's work alone raises the score by 0.3 to 0.5. The owner's three short sittings raise it by more than 2.

## 3. The order at a glance

| Stage | What | Who | Ends with |
|---|---|---|---|
| A | Fixes to 0.74.0, and a timer built in for testing | Claude, 6 batches | `main` as **0.75.0** |
| B | Release key, then three short test sittings | Owner, about 3 hours over a week | `RESULTS.md` filled in |
| C | Fix what the owner's tests find, before anything else | Claude | `main` as **0.75.1** |
| D | Tests for code no test has ever run | Claude, 8 batches | (goes out with E) |
| E | Fix every weak screen | Claude, 6 batches | `main` as **0.76.0** |
| F | Make the code easier to change, safely | Claude, 2 batches | `main` as **0.77.0** |

This plan goes ahead of the night list's batches 5 to 10, the way batch 1 ("Fixes to 0.72.0") did. It takes in a few night-list items: 6.97 from batch 5, 5.14 from batch 7, and batch 9's open items (8.8, 8.11 and 8.13). Putting it first pauses new features until stage C is done. That changes direction, so it waits for the owner's yes (W2) and then needs a line in `decisions.md`.

Numbers marked "new" are the next free numbers in each phase of `plan.md`. None of them is used anywhere in `docs/` yet, so they can be added without renumbering anything.

## 4. Stage A: fixes to 0.74.0 (Claude, before the owner tests)

| No. | What | Fixes (rating) | Done when |
|---|---|---|---|
| 6.98 new | **Deck page at every width.** First, add a layout check to `walk.rs`: at 1280, 1366, 1536, 1920 and 2560 wide, no key overlaps the phone's bar and no key is cut off. Then fix the overlap. Add 1366 and 1920 to `pc-shots` | Deck at 1920 wide (2), Window sizes (4) | The check fails on today's code and passes after the fix |
| 5.20 new | **Alerts never move the phone's keys.**<br>• The Mic Guard banner floats over the top of the deck. While it shows, the keys under it take no taps and TalkBack skips them. The dock (mic and Panic) is never covered<br>• Levels gets its own space (a sheet over the deck, with cards that scroll) instead of stacking above the keys | Mic Guard banner (7), Levels (5), Touch and layout (6) | A phone test draws the deck with and without each alert. It fails if any key moves or changes size, if a covered key takes a tap, if the dock is covered, or if a Levels card is cut off |
| 6.99 new | **Home tells the truth.**<br>• Home's phone pill uses the Phones page's battery rule (`LOW_PHONE_BATTERY` in `words.rs`: amber under 20% when not charging)<br>• With OBS closed, the Mic card says "Watching Windows' mic: works while another app has the mic open", with no "No mic" chip<br>• The three rings stay (the owner's choice, 6.56). Each gets its name on the ring and a note of what a full ring means, so matching ring to number never depends on colour alone<br>• "Live" said once<br>• "2 things to check before you go live"<br>• "Disk space" instead of "Check" | Home on air (6), Home with OBS closed (5), Home off air (8) | Tests on Home's words, one per state, find no line that contradicts another. Home and Phones call the same battery rule. A picture shows each ring with its name |
| 8.14 new | **Test report, built in.** Off unless turned on, and nothing leaves the PC.<br>• The phone times each tap from touch to OBS's answer, and sends the number with its next message<br>• The PC times Panic until everything is hidden, and checks its own CPU and memory every 10 seconds<br>• It counts reconnects, Mic Guard warnings and dismissals<br>• Settings › Test report shows the middle tap (half are faster) and the 95th-fastest of every 100, with Copy report | Proof (1). Makes 8.5 possible | A test feeds in known times and gets the right middle and 95th-fastest values. The report lists the rows of `RESULTS.md`. The no-internet check passes |
| 5.24 new | **Pairing secret in the Android Keystore** (Android's own safe for keys, there since Android 6). The secret is stored sealed by a key that never leaves Android. Old secrets aren't moved over: 8.8's new key means every install is removed once anyway | Phone security (5), Android parts (4) | A test with a stand-in key store shows a new pairing stores only the sealed secret. The owner pairs once after the reinstall (stage B) |
| 8.19 new | **Docs and pictures match the code.**<br>• Fix `feature-map.md`'s 6 wrong rows, `status.md`'s billing line, and `plan.md`'s "Now" line and night-list states<br>• Rewrite `RESULTS.md` tests 2 and 3 for the rebuilt apps (paste in the test report). The noise test runs with the mic muted in OBS, because only a muted mic can raise "talking while muted". `architecture.md`'s Mic Guard target says the same<br>• Add `try-the-app.md` steps for the home-screen widget and for the USB cable (6.91)<br>• The phone's pictures use real icon names (`snapLeft`, `snapRight`, `calculator` and the rest)<br>• Delete the 52 old pictures in `pc/app/shots`. The picture tool refuses to run without an output folder<br>• The phone's "big text" picture sets text size the way `EverySizeTest` does<br>• Drop the picture that shows "Done" next to "OBS said no" | Docs match the code (4), Picture checks (3), Icons (4): the 11 plain icons | `npm test` fails if `pc/app/shots` holds pictures. The picture tool errors without a folder. Phone tests fail if a picture names an icon the phone doesn't have, or if the big-text picture's text size is wrong |

## 5. Stage B: the owner's part (about 3 hours over a week)

Do these in this order. Each sitting fits inside the 2 hours a day.

| When | What | Minutes | Done when |
|---|---|---|---|
| Before 0.75.0 is built | **8.8 release key:** follow `docs/release-key.md` (keytool, then three GitHub secrets). Doing it before 0.75.0 means the one uninstall and re-pair happens with the build that has the fixes | 5, plus about 5 to reinstall and pair | The build log says "Release key: yes" |
| Sitting 1 | **8.2, starting with what no test has ever run.** Install 0.75.0 on the laptop and the Asus. Then, from `try-the-app.md`:<br>• The PC app steps 5, 6, 9 and 13: laptop keys, tray, Mic Guard with OBS closed, Undo from anywhere<br>• The phone app steps 18 (tray alerts), 32 (mini deck over a game: the game keeps the focus), 34 (tiles), 35 (while live) and 43 (Mic Guard in a call)<br>• The widget and USB cable steps that 8.19 adds<br>Last: go live, lock the phone for 10 minutes, then press Panic on its tile | 60 | Each step marked works or not in `RESULTS.md`, with what happened. Panic from the tile hides everything |
| Sitting 2 | **8.5, measured with the test report on.** Use a test stream, or Record only:<br>• 50 taps idle, then 50 taps with a game and a recording running<br>• Panic 10 times, each with Undo<br>• Talk while muted 20 times<br>• 20 minutes with the mic muted in OBS, not talking, with the fan and typing going<br>• Wi-Fi off for 30 seconds, once<br>• Restart OBS, once<br>Then press Copy report and paste it into `RESULTS.md` | 60 | `RESULTS.md` tests 2 and 3 filled in. Targets: middle tap under 150 ms; the 95th-fastest of 100 taps under 300 ms; Panic under 300 ms; 20 of 20 caught within 4 s; no warning in the 20 quiet minutes; CPU under 2%; memory under 100 MB |
| Sitting 3 | **8.4:** small screens on the Asus, and the panel inside OBS at 220 px wide, with photos of anything wrong. **8.12:** Narrator for 20 minutes on the laptop and TalkBack for 20 minutes on the Asus, following steps Claude writes | 40 to 60 | A list of what looked wrong, and of what Narrator and TalkBack missed |
| Any normal stream | Leave the test report on through a 3-hour stream | 0 extra | Memory at the end within 10% of the start |
| Later, a few steps a day | The rest of 8.2: every other step in `try-the-app.md` | – | Each step marked works or not |

## 6. Stage C: fix what stage B finds (Claude, before anything else)

| No. | What | Done when |
|---|---|---|
| 8.8 rest | Once the key exists, builds from `main` fail instead of falling back to the test key | A `main` build without the secrets fails, and says why |
| (from B) | Every fault stage B finds, each with a test that would have caught it | The owner re-checks the failed rows. `main` goes out as 0.75.1 |

## 7. Stage D: tests for code no test has ever run (Claude)

Tests come before any big code change in stage F, so the changes have a safety net.

| No. | What | Fixes (rating) | Done when |
|---|---|---|---|
| 8.16 new | **The Windows computer runs the Windows code.** Every part's tests on `windows-latest`, plus real Windows tests: set and free Ctrl+Alt+P, add and remove the tray icon, send a media key, snap a test window, the mini deck's no-focus window, and the "not installed" or "no device" paths for VoiceMeeter and app volume. A test that needs a sound device is skipped, with a message saying why | system (5), Tray (5), Windows keys (5), Windows code never run by a test | The Windows job runs `cargo test --workspace`, and the new tests pass there |
| 8.13 rest | The Windows job opens the window and reads the app's memory after 20 seconds | Speed (–) | The job fails above 100 MB |
| 8.15 new | **Real OBS checks, if OBS will start without a screen.** First try Ubuntu's OBS 30 on a virtual screen. If it starts, the OBS client's request tests run against it as well as against the stand-in, in a separate GitHub job (the normal checks stay offline). If it won't start, this item is dropped and the owner runs 9.8's OBS button instead | obs (8): "the stand-in can share the client's wrong ideas" | A request that the stand-in answers differently from real OBS fails the job. Or the item is dropped, with the reason in `plan.md` |
| 8.11 rest | Walk-throughs for pairing a phone and for adding a Panic step (already "come next" in `plan.md`) | Tests (7) | Both walks pass, and fail when a button does nothing |
| 5.23 new | **Phone logic into shared code.** `PhoneController` is split into connection, deck state, sounds, chat and live state, in shared code the phone tests reach. Each message to the PC gets its own type, checked against `tests/vectors`, which both apps already check | PhoneController (3), Android parts (4), phone Tests (5) | `PhoneController` is under 300 lines, each part moved out has tests, and a misspelt message type no longer builds |
| 8.17 new | **Android Lint in the checks.** Lint is Google's checker; it finds code that would crash on older Android. Calls that would crash on Android 6 to 9 (the Asus's range) count as errors. It runs offline, like every check | Phone reliability (3) | `lintRelease` runs in `npm run check` and on GitHub, and passes |
| 8.18 new | **cargo-deny,** a tool that reads every Rust package's licence and checks a public list of known security problems. A build tool only, MIT or Apache-2.0; its row goes in `legal-checklist.md`. The licence check (the no-GPL and no-LGPL rule, made automatic) needs no internet, so it runs in `npm run check`. The security check downloads its list, so it runs only in the GitHub job | Dependencies (6) | The licence check fails on a GPL crate. The GitHub job fails on a known security problem |
| 9.8 new | **A Check button for every app:** OBS, vMix, Streamlabs, VoiceMeeter, Elgato and Home Assistant. Each sends requests that change nothing and lists what passed and failed, so any tester who has that app can confirm it in one click | vMix, Streamlabs, Elgato, Home Assistant (6), never run against the real apps | Each button is tested against its stand-in. The owner runs the OBS one |

## 8. Stage E: fix every weak screen (Claude)

| No. | What | Fixes (rating) | Done when |
|---|---|---|---|
| 6.97 | **Deck page polish** (already in `plan.md`, the owner's wish of 12 December): one toolbar instead of four rows of controls above the keys, the deck and page tabs in one row instead of 7 tabs, the preview sized to the window | Deck, normal window (7), Easy to learn (7) | As written in `plan.md`, and 6.98's layout check passes at every width |
| 6.100 new | **PC screen fixes:**<br>• Edit deck's side panels push the grid aside instead of covering it, and the help line wraps<br>• Select several says "Pick a page" and "Pick a colour"<br>• A sound's row becomes name, Play, a volume slider and ⋯<br>• Routines edits in the side editor frame (6.63), with the same step buttons as Panic<br>• The Streaming page's texts wrap; its subtitle says "This stream" while live<br>• One hint on step fields, not two<br>• "Pick a running program" beside typing a file name<br>• Pairing's message in the normal font<br>• The panel inside OBS gets icons with words, and on-air and muted states | Select several (5), Sounds list (5), OBS panel (5), Edit deck (6), Routines (6), Streaming (6), Comes up by itself (6), Consistency (6) | 6.98's layout check also fails on text cut short with "…" at 1280 wide. The walks open Routines in the side frame. The new pictures are looked at |
| 5.21 new | **Phone icons and states:**<br>• Record as a filled dot<br>• A first-time tip for the hold hand<br>• Icons instead of typed ✓ ▲ ▼<br>• The chosen option filled and ticked<br>• Light look key edges at 3:1 contrast<br>• Dock pins named on long press<br>• List view always shows a key's name, even for an icon-only key (the Clip row)<br>• "Mic/Aux" kept on one line<br>• Plainer Focus wording<br>Words on keys stay off, as the owner chose on 10 December, unless stage B shows wrong taps | Icons (4): the other two faults, Deck upright (7), List (6), Dock pins (5), Settings sheet (6), Light look (6), Hidden (9), Before you go live (8), Focus (7) | A phone test fails if a typed ✓ ▲ ▼ is left on any screen, if List view drops a name, or if a chosen option or a light-look key edge is under 3:1 contrast |
| 5.22 new | **"Not connected" says what to check:** same Wi-Fi, the PC app open, Windows' network set to Private; and "Use a USB cable" | Not connected (6) | A phone test sees the three checks and the cable link |
| 5.14 | The corner dot only when it means something (already in `plan.md`) | Consistency | As written in `plan.md` |
| 5.25 new | **Chat:** coroutines instead of threads that sleep. Coroutines are Kotlin's built-in way to run background work that can be stopped cleanly. Plus a clear message when a source stops working ("YouTube chat stopped: the site changed") | chat (4), Background work (5) | No `Thread.sleep` left in the chat code (a source check). A stand-in broken page shows the message within 30 s |

## 9. Stage F: code that is easier to change (Claude, only after stage D)

| No. | What | Fixes (rating) | Done when |
|---|---|---|---|
| 6.101 new | Split `ui.rs` by page, and `deck.slint` into parts (key grid, page tabs, phone's bar, side panel). The grid's height is worked out once and the bar uses it, which ends bugs like the 1920 overlap | ui.rs (4), Slint screens (5), Size and readability (5) | No function in `ui.rs` over 150 lines (a source check). Walks and pictures are unchanged |
| 5.26 new | Split `DeckScreen.kt` by part: dock, key, alerts, Levels, settings sheet | ui (5) | Under 800 lines per file. Pictures unchanged |
| rule | The core's long functions (`parse` 304 lines, `handle` 236, `hide` 204) are split when next touched, not in a batch of their own | core (8) | – |

## 10. Waits: the owner decides; recommendations given

| No. | Decision | Recommendation |
|---|---|---|
| W1 | YouTube and Kick chat are scraped from the sites and can break at any time | Keep them, marked "may stop working", with 5.25's clear message. The official routes wait for stage 6 (L.3) |
| W2 | Put this plan ahead of the night list, pausing its new features until stage C is done | Yes. Building outran checking (769 commits in 16 days), and proof is what the score lacks. A line goes in `decisions.md` |
| W3 | Signed Windows installer | Stays a stage 3 wait (`production.md`). `try-the-app.md` already explains "More info, Run anyway" |
| W4 | Mic Guard with OBS closed works only while another app (a call, a recorder) has the mic open. The app could open the mic itself to read a level, but then Windows would show its mic-in-use icon by the clock all day | Keep the limit. The case that matters most, talking while muted in a call, always has the call holding the mic open. A mic-in-use icon from our app all day would make people think we listen in. 6.99 makes the Mic card say when it works |

## 11. How every batch is done

- One plan item per batch into `develop` (CLAUDE.md), checked with `npm run check:changed`, with pictures retaken and `status.md`, `modules.md` and `plan.md` updated in the same pull request.
- Every bug fix lands with the test that would have caught it.
- `main` only at the four release points (0.75.0, 0.75.1, 0.76.0, 0.77.0), with `VERSION` raised: the middle number for new features, the last for fixes.
- The changed-picture list is looked at every time. From 6.98 on, a layout fault fails the check even if nobody looks.

## 12. Not in this plan

| What | Where it waits |
|---|---|
| Signed installer, store listing, crash reports | Stage 3 and stage 6 (`production.md`) |
| Accounts, pricing, licences, official chat APIs | L.3 |
| iPhone and Mac (the "Reach" score) | L.2 |
| Hindi gaps ("min" and two screen-reader labels) | L.1 (owner: not now) |
| "V:" in front of vertical keys' names | Stays: the owner's choice (11 December) |
| The rest of the night list's batches 5 to 10 | Resume after stage C, once W2 is decided |
