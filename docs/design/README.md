# Design screenshots

## Screens as built

These are the design record now: the real screens, retaken by `python website/screenshots.py` whenever a screen changes, and shown on the website. They are in `website/src/img/`.

| File | Screen | Module |
| --- | --- | --- |
| app-phones.jpg | Phones: QR code, "Don't show this on stream", paired phones with Rename and Remove | 2 |
| deck.jpg, small.jpg, list.jpg | The phone deck live: Medium, Small and List keys, the scene on air outlined and saying "On air" | 3, 27 |
| deck.jpg, panic.jpg | The bottom bar: Mic, pinned keys, Undo, Panic; after Panic: mic muted, break scene, Undo ready | 4, 21 |
| mic-guard.jpg, app-micguard.jpg | Mic Guard: the red full screen with Unmute now / I meant it; the laptop's switch and Check my mic | 5 |
| dock.jpg | The panel inside OBS: Panic, Undo and Mic Guard in a narrow dock | 7 |
| work.jpg, meetings.jpg | Work and Meetings decks: one action per key, with Mic everywhere on Everyday | 18, 19 |
| app-chooser.jpg | What will you use it for? Streaming, Meetings, Work, Everyday, Presenting, Gaming, Editing | 22, 23 |
| app-deck.jpg, app-bar.jpg | The deck editor and the phone's bottom bar | 12 |
| app-settings.jpg | Settings | 6 |

## The first design canvas

Rendered from the design canvas (https://claude.ai/artifact/SW1QQ9QyediMkxV4HqM2pe), where every screen is a clickable prototype.

| File | Screen |
| --- | --- |
| deck.png | Live deck: big keys and the Mic, Cam, Panic safety bar |
| micguard.png | Mic Guard: talking while muted |
| brbdeck.png | BRB page that opens by itself |
| recap.png | After the stream: recap and highlights |
| preflight.png | Pre-stream check |
| status.png | Stream status in plain words |
| privacy.png | After Panic: everything hidden, with Undo |
| chat.png | Chat and the "Needs you" queue |
| mixer.png | Volume mixer |
| setuphub.png | Setup hub |
| pro.png | Pro upgrade (comes in stage 6) |
| onb1.png | Laptop first run: welcome |
| onb2.png | Laptop first run: find OBS |
| onb3.png | Laptop first run: connect the phone |
| onb4.png | Laptop first run: practice mode |
| brand01.png | Brand board |

## Where the screenshots are behind the plan

The plan changed on 15 November 2026 ([decisions.md](../decisions.md)). Until the canvas is updated, the docs win over these pictures.

| File | What no longer matches |
| --- | --- |
| Every screen with the name | They say "Deckhand"; the product is now called "KreZ Control" |
| onb1.png | Uses Elgato's "stream deck" for our product; says "OBS Studio 28 or newer" (now 30); promises "about 2 minutes" before we have measured it |
| onb3.png | "No app to install" (the Android app is now a second way in); the logo inside the QR code (old cameras need a plain code) |
| onb4.png | "Connected by USB" (USB comes in stage 4) |
| micguard.png | The note at the bottom: the silent-mic warning is free, crackle warnings are Pro |
| pro.png | Silent-mic alerts are free now; Kick is later; the buy button can't appear inside the Android app |
| setuphub.png | The "Upgrade" button can't appear inside the Android app |
| deck.png and the other live screens | The slot between Mic and Panic is the streamer's choice, not always Cam |
| brand01.png | The name, the backup names, and Elgato's term in "a stream-deck key" |
