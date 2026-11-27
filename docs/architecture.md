# Architecture

The phone holds no settings and does no work: it sends taps and shows what the laptop app tells it. All stream data stays on the streamer's laptop and phone.

Three laws shape everything below:

1. **Never in the stream's path.** We only send commands to OBS. If our app crashes, OBS keeps streaming.
2. **Never guess.** The phone shows a state only after OBS confirms it.
3. **Never listen in.** Mic Guard reads a level meter, never the sound itself. The app never watches the keyboard.

```
Phone: web page in Chrome (no install)   or   Android app (the same page in a thin shell)
   |  Wi-Fi (QR code)   or   USB cable (stage 4)
   v
Laptop app (Python 3.11+, asyncio)
   |- aiohttp: serves the phone page + one WebSocket "live link"
   |- OBS link: obs-websocket v5 (built into OBS, port 4455), our own small client
   |- Windows: per-app volume, media keys, shortcuts, tray icon
   '- settings.json (one file, easy to back up)

Later, Pro only: a licence key, checked without any login
Later, if users ask: open-source OBS plugin
```

Works with OBS Studio 30 or newer on Windows 10 (22H2) and 11. We claim only what we test.

## Stack

| Part | Choice | Why |
| --- | --- | --- |
| Laptop app | Python 3.11+ with asyncio; we bundle Python, users never install it | Light, quick to build, good Windows libraries |
| Phone page | Plain HTML, CSS and JavaScript | Opens fast on old phones and old Chrome |
| Phone app | A thin Android shell around the same page, built in GitHub Actions | Same screens; adds what a page can't do; no Android Studio on the old laptop |
| Web + live link | aiohttp | HTTP and WebSocket in one small dependency |
| OBS | Our own client on aiohttp's WebSocket, about 150 lines | No extra library. The popular one, obsws-python, is GPL and would force our whole app to be GPL |
| Mic level | The meter OBS already sends; Windows' own meter (pycaw) as the fallback | OBS reports the level even while the mic is muted, so we never open the mic |
| Per-app volume | pycaw | Windows audio sessions |
| Music keys, shortcuts, Panic shortcut | Windows calls directly (`SendInput`, `RegisterHotKey`) | We press keys and register named shortcuts. No library that can watch every key press |
| Tray icon | Our own small wrapper around the Windows tray | The only thing on screen while streaming |
| Setup and editor | A page served to the laptop only, shown in the app's own window: pywebview on Microsoft WebView2 (part of Windows), in its own small process (`system/appwindow.py`). Edge in app mode if that can't start | The deck never waits on the window; closing the window asks keep running or quit |
| Packaging | MSIX through the Microsoft Store, for testers too | Signed by Microsoft, so no antivirus or SmartScreen scare |
| Owner test builds | A Setup.exe (Inno Setup; per-user, Start menu, uninstaller) and the same app as a zip: Python's official embeddable package, the app and its packages, and a Start file (`scripts/build_windows.py`); an APK built by Gradle. Both from GitHub Actions on every push to `main`, in the release "Latest test build" | No installer and no packing tool, so nothing GPL; unsigned, so Windows and Android warn before installing |

## Mic Guard

1. OBS sends a level for every active sound input 20 times a second. For a muted input the first two numbers drop to zero, but the third (the input peak) still shows the real level. We read that one.
2. "Talking" means at least 1.5 seconds of steady sound above the quiet-room level within the last 3 seconds. Steady means unbroken for 0.15 seconds or more, so a key press doesn't count, and one cough doesn't add up. The quiet-room level and the voice level are measured during the first-run tour.
3. **Check my mic** in Setup measures both: 5 seconds of quiet, then 5 seconds of talking, read from OBS's meter (nothing recorded). The warning level it picks is saved as `micGuard.thresholdDb`.
4. Talking while muted: the phone turns red and buzzes, with "Unmute now" and "I meant it".
5. Silent for 2 minutes while live and not muted (unplugged, wrong mic, hardware switch off): a calmer warning.
6. Alerts never make a sound on the laptop, because OBS would broadcast it.

Checked against the OBS source code on 15 November 2026; stage 1 proves it on real hardware. If the OBS meter can't be used, the fallback is Windows' own level meter, which also records nothing.

## Messages

Every message carries the protocol version `v`. When a phone connects, the laptop sends a fresh random challenge:

```json
{"v": 1, "type": "hello", "challenge": "…"}
```

The phone's first message is a `join` naming its phone ID, then presses. Each is sent as text inside a signed envelope:

```json
{"m": "{\"v\":1,\"type\":\"press\",\"n\":41,\"c\":\"…\",\"key\":\"main.4\",\"how\":\"tap\"}", "sig": "…"}
```

`sig` is HMAC-SHA256 of `m`'s exact text with the phone's pairing secret. Signing the text, not the parsed fields, means the phone's JavaScript and the laptop's Python never have to agree on key order. Code: `project_control/link/protocol.py` (laptop) and `project_control/ui/phone/sign.js` (phone).

The laptop answers every press, sends state when it changes, and sends alerts when needed:

```json
{"v": 1, "type": "ack", "n": 41, "ok": true, "toast": "Clip saved — last 30 seconds"}
{"v": 1, "type": "state", "live": true, "liveSince": 1794772800, "scene": "Gameplay", "mic": "on", "cam": "on", "health": "good"}
{"v": 1, "type": "alert", "kind": "mic_guard", "text": "You're talking, but your mic is muted"}
```

- Every press gets an `ack` within 300 ms: done, or a plain reason why not.
- `state` is sent in full when a phone connects, then only when something changes. The phone runs the clock itself from `liveSince`, so nothing is sent every second.
- `{"v": 1, "type": "tick"}` goes to each phone every 10 seconds. A phone that hears nothing for 25 seconds knows the Wi-Fi dropped (even when the link never closed cleanly), dims its keys, says so and reconnects.
- Each message is numbered (`n`), carries the connection's challenge (`c`), and is signed (`sig`) with the secret from pairing. `n` must rise within a connection, and the challenge is new for every connection, so a copied or replayed message is refused.
- A page opened over plain `http://` on the home network gets no built-in crypto from Chrome, so the phone page carries its own small SHA-256 (`sign.js`, about 6 KB). A test runs it in Node against the laptop's checks.
- If `v` doesn't match, the phone says "Update your laptop app" (or "Update the app") instead of breaking.

What the phone sends (all signed): `join`, `golive` (start the stream after seeing the check), `fix` (`what`: `unmute`, `replay` or `micguard`), `press` (`key` as "page.index", "page.index.folderPage.index" inside a folder, or "b.index" for a key pinned to the bottom bar, plus the `deck` id so a stale deck is refused), `panic`, `undo`, `mic` (the bar's Mic button), `level` (the Deck's Levels: `which` is `mic` or `desktop`, never a source's name, with `volume` 0 to 100 where OBS's own fader sits, or `mute` true or false; sent at most about 7 times a second while a slider moves), `mic_guard` (`answer`: `unmute` or `meant_it`), `opened`. What the laptop sends: `hello`, `deck` (labels, icons and kinds only; never what a laptop key runs; `bar`: up to two pinned keys, shown after Mic), `state` (with `canUndo`, the laptop's clock `now`, and `levels`: the mic and desktop audio as OBS confirmed them, each `which`, `name`, `muted` and `volume` 0 to 100 on OBS's fader scale, `core/levels.py`), `progress` (to the phone that pressed a key with several steps: `n`, `step`, `of`, and `wait` in seconds during a wait), `toast` (`text`: something the laptop did by itself, like switching decks), `ack` (with `check`, the problems still to fix, when a key that starts the stream was held back for the check before going live, and after a `fix`), `alert`, `alert_clear`, `refused`. Code: `project_control/core/hub.py` and `project_control/web/server.py`; the page is `project_control/ui/phone/`.

Pairing by typed code: the laptop shows a 6-digit code (one phone, 5 minutes, locked after 10 wrong tries). The phone sends it unsigned; the laptop's Setup page asks "Yes, pair it?"; only then does the laptop send that phone its ID and secret, once, over the Wi-Fi.

### Changes the final designs need (not built yet)

The final designs of 27 November 2026 ([design/build-guide.md](design/build-guide.md)) need these message changes. Each moves into the text above in the same pull request as its code, with the module that builds it ([modules.md](modules.md)).

| Change | Why | Module |
| --- | --- | --- |
| `deck.bar` grows from 2 pinned keys to 4; Panic stays outside the list, at the end the phone chose (Look › Panic side) | The bar editor: up to 5 buttons with Panic | 49 |
| `fix` gets `what: scene` (switch to the start scene); Windows pop-ups is never a fix | Before you go live: Fix the safe ones | 48 |
| `state` gains `preview` (the Next scene) and `studio` (Studio Mode on or off) | Preview first; Ready on the tally | 45, 51 |
| `panic` answers with one result per step (`steps`: camera, mic, scene, sound, each ok or not, with the reason) and the PC keeps the snapshot that Undo restores; `undo` can name one item (`item`) to bring back | The Panic sheet ticks each row and brings back one thing | 46 |
| `mic_guard` gets `answer: pause` (10 minutes, then on again by itself); `meant_it` waits 5 minutes of talking before asking again | Mic Guard: Pause instead of "don't warn me again" | 47 |
| A new `sound` message while the Sounds page is open: `playing`, `progress` (0 to 1, at most twice a second), `ended` | Now playing and the pad's progress | 44 |
| `hello` names the phone's job (deck, chat, tally, clock, desk sign, helper); `state` carries the desk sign (`sign`: meeting, focus, free, back) | Phones with jobs; the desk sign | 51, 67 |
| The stream service name (never the key) in `state` before going live | "Going live on YouTube" | 48 |

## Settings file

```json
{
  "version": 2,
  "activeProfile": "Streaming",
  "profiles": [
    {"name": "Streaming", "pages": [
      {"name": "Main", "keys": [
        {"label": "Gameplay", "icon": "scene", "action": {"do": "scene", "name": "Gameplay"}},
        {"label": "Discord", "icon": "keyboard", "action": {"do": "hotkey", "keys": "ctrl+shift+m"}},
        {"label": "Go live", "steps": [
          {"do": "scene", "name": "Starting soon"},
          {"do": "wait", "seconds": "3"},
          {"do": "unmute", "source": "Mic"},
          {"do": "stream.start"}
        ]}
      ]}
    ], "bar": [
      {"label": "Clip", "icon": "scissors", "action": {"do": "replay.save"}}
    ]},
    {"name": "Meetings", "pages": [{"name": "Call", "keys": []}]}
  ],
  "panic": [
    {"do": "mute", "source": "Mic"},
    {"do": "hide", "source": "Webcam"},
    {"do": "scene", "name": "BRB", "transition": "cut"}
  ],
  "micGuard": {"talkSeconds": 3, "silentMinutes": 2}
}
```

- **Version 2** (20 November 2026): profiles of pages, so each purpose (streaming, meetings, everyday) has its own deck. Panic and Mic Guard stay shared: safety doesn't change with the profile. A version 1 file (one list of pages) becomes the "Streaming" profile by itself, and the old file is kept as `settings.v1-backup.json`.
- **What a key can do** is defined once in `project_control/core/registry.py` (the action registry): its fields, icon, words and rules. The settings checks, the editor's forms and the phone's icons all read from it.
- **Keys with several steps** list them under `steps` instead of `action` (a list of one step is the same as `action`). They run in order, each after the last one finished; the first step that fails stops the rest, and the phone says which ("Step 2 of 4: Teams isn't open"). `wait` (0.1 to 30 seconds) is only ever one of several steps. Limits: 12 steps and 60 seconds of waiting in a key. One key runs its steps at a time, and **Panic stops a key that is still running**, so a "Go live" key can never unmute a mic Panic just muted. A key with a step that ends the stream must be held.

- **Vertical streams** (Aitum Vertical plugin): keys `vertical.scene`, `vertical.stream.start`, `vertical.stream.stop` (held), `vertical.record.toggle`, `vertical.clip`. The app talks to the plugin as obs-websocket vendor `aitum-vertical-canvas` (requests `version`, `get_scenes`, `current_scene`, `switch_scene`, `status`, `start_streaming`, `stop_streaming`, `toggle_recording`, `save_backtrack`; events `switch_scene`, `streaming_*`, `recording_*`, `backtrack_*`), read from the plugin's source, `vertical-canvas.cpp`. The plugin answers "success" whatever happened, so a scene switch is confirmed with `current_scene` and a clip with `backtrack_saved`. Code: `project_control/core/vertical.py`. The state sent to phones has `vertical` (scene, live, liveSince, recording, backtrack) or null.
- **Scenes**: every OBS scene gets a key in a new deck; scenes added to OBS later are offered on the Deck page ("Add them"). The app follows OBS's scene list (`SceneListChanged`).
- **Favourites**: `usage.json` beside the settings holds, per deck and per key (its label and what it does), how often it was pressed and the day of the last press; nothing else. Written at most every 30 s and when the app stops. Suggestions (most-used first, two quiet weeks into a "Less used" folder) change the deck only when clicked. Code: `project_control/core/usage.py`.
- **Decks that switch by themselves**: a profile may have `"switchWhen": {"apps": ["ms-teams.exe"], "live": true}`. The laptop reads the file name of the program in front every 1.5 s, only while some deck names a program, and reacts when it changes; the live deck follows the stream as OBS confirms it and the deck from before comes back when it ends. Phones get a `toast` saying why. Code: `project_control/core/autoswitch.py`; on Windows, `GetForegroundWindow` and the process's image name only, never the window title.
- **Looks**: a key may have `"color"` (purple, indigo, teal, orange, pink or sand; never green, red or yellow) and its own `"icon"`. How the deck looks on each phone (key size, text, hand, contrast, buzz) is kept on that phone (`localStorage` `deck.look`), never in this file.
- **Folders**: a key with `"folder": [pages]` instead of `action` or `steps` opens its own pages on the phone (nothing is sent; Back closes it). Up to 10 pages, and never a folder inside a folder. A key inside a folder is pressed as `"page.index.folderPage.index"`.
- **Decks file** (Share on the Deck page): `{"kind": "decks", "format": 1, "app", "appVersion", "exported", "decks": [profiles as above]}`. Decks only: never Panic, Mic Guard or paired phones. Adding one is checked like the settings file and previewed first (`project_control/core/sharing.py`); a newer `format` is refused.
- Code: `project_control/core/settings.py`. Every value is checked when the file is read, and every problem is listed with where it is (`pages[0].keys[2].action: …`).
- Actions (`do`): `scene`; `mute`, `unmute`, `mute.toggle`; `hide`, `show`, `show.toggle`; `stream.start`, `stream.stop`; `record.start`, `record.stop`, `record.toggle`, `record.pause.toggle`; `replay.save`; `volume.up`, `volume.down`; `filter.toggle`; `studio.toggle`, `studio.transition`; `virtualcam.toggle`; `chapter.add`; `sound`; `media` (play_pause, next, previous, volume_up, volume_down, volume_mute); `hotkey`, `app`, `website`, and the rest listed in `project_control/core/registry.py`. Websites must start with `https://` or `http://`.
- Limits: 50 pages, 48 keys a page, labels up to 40 characters. These guard against broken files; the free plan's own limit comes in stage 6.
- The file carries a `version`; updates back up the old file and convert it automatically. A file from a newer app is left untouched and the app says so. A file that can't be read is renamed `settings.broken-<date>.json`, never deleted, and a fresh deck starts with a notice.
- A byte-order mark, which Windows Notepad may add, is accepted.
- Saving writes a new file and swaps it in, so a crash or power cut can't leave half a file.
- Panic steps are scene, mute, unmute, hide and show: OBS steps whose result doesn't depend on what was on before. They run as one OBS batch, always with a Cut, so everything hides together. Before the batch, the app reads what is on now, so Undo puts back exactly that. Code: `project_control/core/actions.py`.
- A phone may move, rename, copy or delete keys, but can't add a `hotkey`, `app` or `website` key or change what one runs (`laptop_only_changes`).
- Keys follow renames: we store OBS's own ID next to the name when OBS gives one, and listen for rename events.
- Paired phones and their secrets live in a separate file (`project_control/link/pairing.py`), so a shared or backed-up layout never carries them.

## Security

We defend against other people on the same Wi-Fi (a flatmate, a hostel network) and against web pages open in a browser. We can't defend a laptop someone else already controls.

- Listens on the home network only (private IPv4 addresses), never the internet. No port forwarding, ever.
- The QR code carries a one-time secret that never travels over the network. A phone paired with a typed code must be approved on the laptop.
- Every press is signed with that secret and numbered, so another device can't fake or replay one.
- The phone can press keys. It can't create or change keys that run programs, shortcuts or websites; that happens on the laptop only.
- The setup and editor pages answer only on the laptop itself and need a token that the tray icon hands over. Every request is checked for the right Host and Origin, so a web page can't reach in.
- Key labels, scene names and chat are always shown as plain text, never as HTML.
- The OBS password stays on the laptop. We read it from OBS's own settings when connecting and keep no copy. The phone never sees it.
- Twitch and other tokens go in Windows Credential Manager.
- At most 20 presses a second per phone, so a stuck screen can't flood OBS. At most 24 phone links at once, and at most 1000 messages waiting for one phone.
- Every message type and every laptop window action is tested with hostile values (`tests/test_hostile_input.py`): always an answer, never a crash.
- Paired phones are listed on the Setup page and can be removed with one click; a removed phone is disconnected at once.
- On Windows, Ctrl+Alt+P is Panic and Ctrl+Alt+U is Undo, from any window. The app registers these two shortcuts with Windows and never sees any other key.
- Settings and paired phones live in `%APPDATA%\project-control` on Windows (not named after the product, so a rename keeps them).
- Honest limit: plain Wi-Fi can't stop a skilled attacker who tampers with the network itself. On shared Wi-Fi, use the Android app (encrypted link) or a USB cable.

## When things go wrong

| What happens | What the streamer sees | What we do |
| --- | --- | --- |
| Our app crashes | Phone: "Lost the laptop. Reconnecting…" within 3 s | OBS keeps streaming; the app starts again and reconnects |
| OBS closes or restarts | Keys grey out: "OBS is closed" | Reconnect by itself when OBS is back |
| Wi-Fi drops | A banner on the phone, a notice in the tray | Panic still works from the laptop keyboard and the tray |
| Phone dies or locks | A notice in the tray | The same |
| Power cut while saving | Nothing | Settings are saved by swapping whole files |
| A file of ours is damaged (settings, paired phones, sounds list, key counts) | The app starts as usual; paired phones pair again if their file was damaged | The damaged file is kept aside, never deleted |
| A bug while handling a tap or a click | "That didn't work. Try again." (phone), or the reason in words (laptop) | Logged; the link stays up and the next tap works |
| OBS password changed, or remote control switched off | One plain fix on the laptop | Read OBS's settings again and reconnect |
| A scene or source was renamed or deleted | The key says "Not found in OBS" | Follow renames; never press blind |

The connection doctor checks the common causes in order: remote control off in OBS, Windows Firewall prompt dismissed, Windows network set to "Public", guest Wi-Fi that keeps devices apart, phone on mobile data, laptop address changed.

## Speed targets

| Measure | Target | How we measure |
| --- | --- | --- |
| Tap to OBS action | Half of taps under 150 ms, 95 of 100 under 300 ms | Finger down on the phone to OBS confirming; 50 taps with a game and a recording running |
| Panic to fully hidden | Under 300 ms, every time | 20 presses |
| Laptop app CPU | Under 2% of the whole CPU | Task Manager average over a 1-hour test stream |
| Laptop app memory | Under 100 MB, and not growing | Start and end of a 3-hour session |
| Phone page | Opens in under 2 s, under 300 KB, runs 3 hours without a reload | Chrome remote debugging on the old phone |
| Mic Guard | Alert within 4 s of starting to talk while muted (3 s of talking, then under 1 s to reach the phone); no false alarm in 20 minutes of fan and keyboard noise | 20 tries, then the noise test |
| First run | First key press within 3 minutes for 8 of 10 new people (aim: 2 minutes) | Timed, with nobody helping |

## Phone page on old phones

- Write for Chrome 95, the last Chrome for Android 5, until `spikes/RESULTS.md` tells us the real phone. Anything newer needs a fallback.
- Fonts: two weights of the brand font, cut down to the characters we use, under 60 KB in total. The phone's own font is the fallback, and is what Hindi uses.
- No animations in old-phone mode; the mic meter refreshes at most 10 times a second and only while visible.
- A plain web page can't keep the screen on. The page points to the Android app or to Android's "Stay awake" setting.

## Phone app

- One screen holding a WebView that loads the same page from the laptop. All screens stay in the page, so the app rarely needs an update.
- Anything only the app can do goes through one small `bridge` object in the page, with a plain-browser fallback for each call.
- Extras: keeps the screen on, scans the QR code, finds the laptop on the network, full screen, buzzes for Mic Guard.
- Encrypted link: the laptop makes its own certificate, the QR code carries its fingerprint, and the app refuses any other. Planned for stage 3.
- Built and signed in GitHub Actions. The signing key never goes in the repository.
- Supports Android as old as the test phone allows. Android 17 and newer ask the user before an app may reach the local network; we request that when it applies.
- It sells nothing and links to no payment page, because of Google Play's billing rules.

## Ways to connect

| Way | When |
| --- | --- |
| QR code over Wi-Fi, scanned with the phone's normal camera | Stage 2 |
| Typed: open the address shown on the laptop (like `192.168.1.23:8765`) and type a 6-digit code | Stage 2 |
| Android app: scans the QR code itself, then finds the laptop by itself | Stage 3 |
| A panel inside OBS (Docks › Custom Browser Docks, the address from Setup) with Panic, Undo and Mic Guard. No plugin | Written 20 November 2026 |
| QR code inside OBS (the same panel shows it) | Stage 4 |
| USB cable through Android debugging; needs a one-time phone setting | Stage 4, if its test passes |
| Open-source OBS plugin | Later, only if people get stuck turning on remote control |

## Finding OBS

OBS can be installed four ways (installer, Steam, Microsoft Store, portable folder), and its settings live in a different place for each. We look in all four, tell the user what we found, and ask when we can't find it. We never change OBS's files: the user ticks "Enable WebSocket server" once, and we read the password after that.
