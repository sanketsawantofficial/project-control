# Architecture

The phone holds no settings and does no work: it sends taps and shows what the laptop app tells it. All stream data stays on the streamer's laptop and phone.

```
Phone (plain HTML/CSS/JS)
   |  Wi-Fi (QR code)  or  USB cable (later)
   v
Laptop app (Python 3.11+, asyncio)
   |- aiohttp: serves the phone page + one WebSocket "live link"
   |- OBS link: obs-websocket v5 (built into OBS 28+, port 4455)
   |- Windows: mic level, per-app volume, media keys, shortcuts
   '- settings.json (one file, easy to back up)

Later: open-source OBS plugin (QR inside OBS, no password)
Later, Pro only: licence check in the cloud, works offline for 30 days
```

## Stack

| Part | Choice | Why |
| --- | --- | --- |
| Laptop app | Python 3.11+ with asyncio | Light, quick to build, good Windows libraries |
| Phone page | Plain HTML, CSS and JavaScript | Opens fast on old phones and old Chrome |
| Web + live link | aiohttp | HTTP and WebSocket in one small dependency |
| OBS | obsws-python (WebSocket v5) | Requests plus live events |
| Mic level | sounddevice in tests; Windows audio APIs later | Reads the mic even when OBS has it muted |
| Music keys | Windows media session | Works with Spotify, browsers and most players |
| Shortcuts | pynput | Discord keybinds and other hotkeys |
| Tray icon | pystray | The only window on the laptop |
| Packaging | MSIX for the Microsoft Store; a zip while testing | Free signing and updates through the Store |

## Messages

The phone sends:

```json
{"type": "press", "key": "main.4", "how": "tap"}
```

The laptop answers with state, plus alerts when needed:

```json
{"type": "state", "live": true, "uptime": "1:24:36", "scene": "Gameplay", "mic": "on", "cam": "on", "health": "good", "toast": "Clip saved — last 30 seconds"}
{"type": "alert", "kind": "mic_guard", "text": "You're talking, but your mic is muted"}
```

## Settings file

```json
{
  "pages": [
    {"name": "Main", "keys": [
      {"label": "Gameplay", "icon": "scene", "action": {"do": "scene", "name": "Gameplay"}},
      {"label": "Clip", "icon": "scissors", "action": {"do": "replay.save"}},
      {"label": "Discord", "icon": "headphones", "action": {"do": "hotkey", "keys": "ctrl+shift+m"}}
    ]}
  ],
  "panic": ["cut_to:BRB", "mute:Mic", "hide:Webcam"],
  "micGuard": {"talkThresholdDb": -45, "silentMinutes": 2}
}
```

Every settings file carries a schema version; updates back up the old file and convert it automatically.

## Security

- Listens on the home network only, never the internet.
- The QR code carries a one-time pairing code; new phones are approved on the laptop.
- The OBS password stays on the laptop; the phone never sees it.
- At most 20 presses a second per phone, so a stuck screen can't flood OBS.
- OBS and Twitch secrets go in Windows Credential Manager.

## Speed targets

| Measure | Target |
| --- | --- |
| Tap to OBS action | Under 150 ms on home Wi-Fi |
| Panic to fully hidden | Under 300 ms |
| Laptop app CPU | Under 2% while streaming |
| Laptop app memory | Under 100 MB |
| Phone page | Opens in under 2 s, under 300 KB |
| Mic Guard warning | Within 1 s of speaking while muted |

## Ways to connect

| Way | When |
| --- | --- |
| QR code over Wi-Fi, scanned with the phone's normal camera | Stage 2 |
| Type a code | Stage 2 |
| QR code inside OBS (custom browser dock served by the laptop app) | Stage 3 |
| USB cable, screen stays on (Android helper app) | Stage 4 |
| Open-source OBS plugin: no WebSocket settings, no password | Stage 4 |
| Bluetooth backup: the phone acts as a keyboard for OBS hotkeys | Stage 4 |
