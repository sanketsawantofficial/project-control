# Product

**In one line:** Phone as laptop control deck.

**What it is (owner, 11 December 2026):** KreZ Control turns a spare Android phone into a control deck for your laptop. Tap keys on the phone to run things on the laptop: OBS scenes, mute, sounds, clips, app shortcuts, meetings and games. A safety net (Panic, Mic Guard, the pre-stream check) catches mistakes before anyone sees them.

**Modules (plan 6.35):** Core and Safety are always on; Streaming, Sounds, Gaming, Work and meetings, Editing and Everyday are picked in the first run and switched in Settings › Your setup › Modules. A module off hides its things everywhere (PC and phones) and never deletes anything. The list: [modules.md](modules.md#product-modules-plan-635).

**Before (still true):** a control deck for everything on your laptop. A spare phone (and the laptop's own window) becomes a deck of keys for work, editing, streaming, gaming and everyday shortcuts: apps, websites, keys, media, meetings, and OBS Studio as one app among them. Pages you swipe through, keys that run several steps, decks for each purpose, import and export. The full list and its status: [feature-map.md](feature-map.md).

**Promise:** pick what your deck is for and it builds itself, then it quietly watches your back: on a streaming deck, you never go live muted without knowing.

**Built for:** anyone with a Windows laptop and a spare Android phone, old ones included. Streamers are one group of them: a small streamer on a laptop with weak graphics, OBS Studio and an old phone on the desk, not yet a Twitch Affiliate.

**Three pillars:** quick setup · kind to old hardware · catches mistakes before anyone sees them.

> **History:** until 20 November 2026 the product was OBS-first; the owner made it a control deck for everything that day, and on 10 December 2026 (plan 9.2) the first run stopped needing OBS. The sections from "First version" down describe the first, streaming-only release and stay true for it. The safety net, the privacy promises and "free first" don't change.

## Our promises

These are public, and every release must keep every one of them.

1. Your stream, audio and chat never touch our servers.
2. Free forever, with no account and no ads. Everything that keeps a stream safe is in the free version.
3. If our app stops, your stream carries on. We only send commands to OBS.
4. The phone shows only what OBS has confirmed. It never guesses.
5. We never sell data. Crash reports stay off unless you switch them on.
6. Every number we quote has a measurement behind it, and we publish how we measured.
7. No tricks when selling: the price you see is the price you pay, 14-day refunds, a pay-once option, and no offers while you're live.
8. Pro never stops mid-stream: it works offline for at least 30 days.

Still to decide before we sell anything: a promise that your deck keeps working even if we stop. See [decisions.md](decisions.md).

## How we differ

Checked in November 2026; prices change.

| App | Free | Paid | What a beginner still has to do |
| --- | --- | --- | --- |
| Elgato Stream Deck Mobile | 6 keys | $2.99 a month, $24.99 a year or $49.99 once; needs Android 9 or newer | Build every key by hand |
| Touch Portal | 2 pages of 8 keys | About $13.99 once | Build pages by hand, find plug-ins |
| Macro Deck, Streamer.bot | Free | None | Powerful, but setup is technical |
| Muted Notification (OBS plugin) | Free | None | Install a plugin; it only plays a sound |

Where we win: the deck builds itself from OBS, it catches mistakes, it speaks plain words, and it runs on phones and laptops the others have left behind. Where we don't compete: hardware decks, hundreds of plug-ins, pro studios.

## Free first

We build and test everything free, with no accounts or payments. Licences and payments come in stage 6, after a free beta with real streamers.

When paid plans arrive, one rule decides what's free: anything that keeps a stream safe stays free forever.

| Free forever | Pro, later ($12 a year or $29 once; ₹499 or ₹1,199 in India) |
| --- | --- |
| 1 phone, 3 pages × 12 keys | Unlimited pages, up to 3 phones at once |
| All OBS and Windows actions | BRB page that runs itself |
| Safety bar, Panic with Undo (phone and laptop keyboard) | Recap with YouTube chapters |
| Mic Guard: talking while muted, and a mic that has gone silent | Mic Guard extras: crackle warnings, per-mic tuning |
| Pre-stream check | Chat tools for Twitch and YouTube |
| Web page and Android app, Wi-Fi and USB | Game profiles, themes, automatic backup |
| Export and import your layout as a file | |

Your layout is yours: saving it to a file and loading it back is always free.

## First version (stage 2)

- **Laptop app:** tray icon; finds OBS; serves the phone page; keeps keys in one settings file.
- **Phone screens:** connect, live deck (3 pages × 12 keys), privacy after Panic, status, quick edit, Mic Guard alert.
- **Laptop page:** first-time setup that builds keys from OBS scenes. The full key editor comes in stage 4.
- **Eight key types:** switch scene · mute or unmute a source · show or hide a source · start or stop stream and recording · save replay · play a sound · hotkey, app or website · music controls.
- **Safety:** Panic on the phone, in the tray and on a laptop keyboard shortcut; Mic Guard; hold-to-end stream; a "Connection lost" banner; two recipes (Start stream, Go BRB).

## Phone app (stage 3)

The web page needs no install and stays. The Android app shows the same screens and adds what a web page can't do:

- The screen stays on, with no hidden phone settings.
- It scans the QR code itself (old cameras often can't) and finds the laptop by itself after that.
- Full screen: no address bar, no accidental back or refresh.
- An encrypted link to the laptop, for shared Wi-Fi.
- Mic Guard buzzes the phone even when the screen has dimmed.

It is free, has no ads and sells nothing. It supports phones as old as our test phone. iPhone and iPad use the web page in Safari; an iPhone app comes only if testers ask for it.

## First run (aim: first key press within 2 minutes, no account)

1. Install from the Microsoft Store (testers get a private link).
2. Welcome: "No account needed."
3. Find OBS and read its remote-control settings by itself, after saying so.
4. Build the deck from scenes, mic, desktop audio and webcam.
5. Connect the phone: QR code, the app, or a typed address and code.
6. 60-second tour on the phone: a scene key, Panic and Undo, "mute and say hello".
7. Practice mode: keys work, going live is locked.

The gate is 8 of 10 new people reaching their first key press within 3 minutes, with nobody helping. We say "about 2 minutes" in public only after we have measured it.

## Not in the first release

Left out on purpose, so the first release stays small. Each comes back only if real users ask: an OBS plugin, Bluetooth backup, Kick, an iPhone app, a Mac app, cloud sync, a marketplace, AI helpers.

Screens for all of this: [design/](design/).
