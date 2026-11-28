# Where we are

The short version, for the owner. Updated with every release.

## Progress

| | Done |
| --- | --- |
| 🧱 Building the free app (36 modules, 4 steps each; module 33 removed) | **100%** |
| 🦀 The new apps, from scratch: PC app in Rust, phone app in Kotlin, website in Astro (6 steps) | **Started**: steps 1 and 2 of 6 done (the foundations; the PC app's core: OBS, decks, Mic Guard, Panic, the encrypted link); step 3, the PC app, under way: 1 of 8 parts done (the engine) |
| 🎨 The final designs, built screen by screen (45 modules, 38 to 82) | **Started**: 4 of 45 built (colours, how keys answer, the stand-in OBS, the Deck) |
| 🧪 Tried on the owner's laptop and phone | **Early**: the app ran, the phone connected |
| 💳 Accounts and payments | On hold by choice, after a free beta |

Version on the website: see the footer of the download page. Every update raises it.

## What's left

0.32.0: the new PC app runs as an app. It finds OBS by itself (reading OBS's own settings for the password), says plainly when OBS is closed, and comes back when OBS opens. Phones it paired stay paired after a restart. On first start it offers to bring your current decks over, once, without touching the current app's file. The check before going live is in it: a Go live key first tells you about a muted mic, the break scene on air or Mic Guard off, and fixes them in one tap. Panic works from the PC with no phone at all. Its window is still plain; the real screens come next. 0.31.0: the new PC app's core is complete. A phone can now pair, see its deck, press keys, run Panic and Undo, move the mic and desktop sliders, and answer Mic Guard, all over the encrypted link. Every light on the phone follows what OBS confirmed. A test does the whole trip, phone to OBS and back. Next: the PC app's screens (step 3), then the phone app's (step 4). 0.30.0: the new link between phone and PC is built. Everything between them is encrypted, and the phone trusts only its own PC. Pair with the QR code (it works once, for 5 minutes, and never holds the secret), or without a camera by checking the same 6 digits on both screens. A stranger on the Wi-Fi can't sign in, can't replay a sign-in, and can't pretend to be your PC. It works with Android 6's TLS. 0.29.0: the new PC app can run every key: scenes, mutes, hiding and showing, going live, recording, clips, Studio Mode, filters, the vertical stream, and keys for your PC and apps (sounds, media keys, Teams, Zoom, Resolve and the rest). Keys with several steps run in order and stop at the first that fails. Panic hides everything in one go with a Cut, and Undo puts back exactly what was on. Every answer says what OBS confirmed. 0.28.0: the new PC app knows what's happening in OBS: the scene on air, whether you're live or recording, the replay buffer, your mic and desktop sound, the vertical stream. It knows only what OBS confirms. Mic Guard is in it too: it notices you talking while muted, and a mic that has gone silent while you're live, from the sound level alone. 0.27.0: the new PC app reads and writes decks. It checks every key the way the current app does, gives every deck, page and key an id of its own (so moving a key never breaks Undo or the phone), saves safely, and brings your current decks over without changing them. A test makes sure a full deck from today's app comes across exactly. 0.26.0: the new PC app can talk to OBS. It has its own small connection to OBS's remote control (sign-in with OBS's password, requests, news from OBS), and a stand-in OBS that behaves like the real one, so every part of the new app can be tested without OBS, and you can try it without OBS too. Nothing on the download page changes yet. 0.25.0: the rebuild has started. The product is being made again from scratch on a new base: the PC app in Rust (one fast program, no Python inside), the phone app in Kotlin (a real Android app for Android 6 and newer; iPhone later from the same code) and the website in Astro. The new link between phone and PC is encrypted both ways, so nobody else on the Wi-Fi can read your chat or fake what the PC shows. This first step builds the three new apps' foundations on GitHub; they show only their name and version for now. The current app stays on the download page until the new ones do everything it does, and your decks will come over. The plan, step by step: docs/rebuild.md. 0.24.1: the download builds use the current GitHub build tools, so GitHub's warnings about old versions are gone. Nothing changes in the app. 0.24.0: the phone's Deck is the new design. At the top, the deck's name; under it a strip that says in one look whether you're live (with the time), which scene is on, and whether your mic is on. Pages sit in one bar; keys show their state in words with a dot; with scene pictures on, a picture fills its key. New: Levels, to set the mic and desktop sound from the phone, where OBS's own sliders sit. On a small phone they open from a button at the top. If the phone loses the laptop, every key says Waiting for PC, and Panic tells you to press Ctrl+Alt+P on the laptop. 0.23.1: the stand-in OBS (for tests, and for trying the app without OBS) now answers everything the new screens need: Preview first, transitions, going live in two steps, sending speed and dropped frames, sound progress, the mic settings window. Nothing changes in the app itself. 0.23.0: keys tell you how a tap is going. If OBS is slow, a key says "Switching…" (or "Unmuting…", "Hiding…") after 150 ms; with no answer 2 seconds later it says "Didn't work" and why, then goes back to what OBS really shows. A key never lights up from your tap alone: only when OBS confirms. If the phone loses the laptop, every key says "Waiting for PC" until it's back. 0.22.0: the new Midnight colours are in the app, the laptop window and the website. Switches say On or Off; the scene viewers see turns red and says On air while you're live; a muted mic is soft red so it never looks like Panic; the old look is still there as the Graphite theme. 0.21.1: the final designs are in the repo. Every screen of the phone app, the PC app and the website was drawn again (new Midnight colours, Panic in one tap with Undo, Mic Guard for calls, Preview first, a desk sign, show plan timers, and more), and each screen is now one module to build. The base comes first: the colours, the shared key behaviour, the stand-in OBS, then the phone Deck screen as the pattern for the rest.

0.21.0: the phone's clock and buttons show unless you pick Full screen; bottom bar can be hidden on one phone; Save key and Save deck clearly apart; toasts and dialogs with types and icons; select many keys at once; more editing shortcuts (Resolve, Premiere, CapCut, Photoshop, Audacity); Neon Coast theme; tidier Settings. 0.20.0: YouTube chat fixed and checked on real streams (main and vertical together); click a key on the Deck page to run it; a calmer Deck page; move or hide Sounds and Chat on the phone per deck; icon buttons; smaller Sounds tiles. 0.19.0: one automatic backup plus your own, with Delete; a finished sound no longer plays again when OBS starts; YouTube chat finds a vertical stream and looks as soon as you go live. 0.18.0: fixes from a fresh look at every screen. Pairing works when the pairing page is already open; Check connection never shows unknown next to a working OBS and takes OBS's password in a box; a new Wi-Fi is noticed without a restart; the phone notices a dropped Wi-Fi within 25 seconds and dims its keys; the scene on screen says Showing; pages with few keys get bigger keys; Phones shows who is connected; first-run buttons stay in view. Website: How it works and Features as neat drawings with rounded corners, like the rest of the design. 0.17.0: privacy policy, terms of use and open-source licences on the website (set CONTACT_EMAIL on Netlify to show a contact address); every screen checked from small phones to ultra-wide, tablets get bigger keys. 0.16.2: one alignment for every tile; a bug and security audit (every tap and click answered, damaged files never stop the app, floods turned away, hostile input tested). 0.16.1: a screen-by-screen polish pass on the phone, the laptop and the website. 0.16.0: the website rebuilt on the same design system: real phone frames, a carousel, what/how/who, why trust it. 0.15.0: one design system for the phone and the laptop (docs/design/system.md): same buttons, tiles, sheets, toggles and colours everywhere, safe areas on phones, loading shapes, Look and Settings grouped. 0.14.1: the phone's Audio page removed; Sounds volumes are a plain slider in steps of 5. 0.14.0: the phone page in Hindi (Look › Language). 0.13.0: each phone can have a job (Everything, Keys, Chat or Sounds), and Kick chat joins Twitch and YouTube. 0.12.0: scene pictures on scene keys, off unless turned on in Look. 0.11.0: Settings › Updates (off unless turned on) tells you when a new version is out. 0.10.0: an Audio page on the phone with OBS volumes and mutes. 0.9.0: automatic deck backups with Restore (Settings › Backups), and Find a key on the Deck page. 0.8.0: Sounds has an add box in the grid, an All sounds master volume and steps of 5; chat comes in bundles so a raid can't slow the deck. 0.7.3: the Sounds page shows a clear frame where to drop files. 0.7.2: YouTube chat now shows on the phone as messages (YouTube blocked its chat box inside the deck). 0.7.1 fixed the download buttons: GitHub had left the newest build hidden, so the website had nothing to serve.

1. 🧪 **Test on the real laptop and phone** (about an hour):
   - the speed tests: `spikes/README.md`;
   - Mic Guard with your real mic;
   - the app window, Quit, the green leaf in Task Manager;
   - mute the mic everywhere, working hours;
   - the Android app with the laptop off, then on;
   - live chat: swipe to Chat; Twitch, and YouTube while you're live;
   - themes and Settings › You;
   - Sounds: add two sounds on the laptop, tap them on the phone's Sounds page while OBS is open, and check they're heard in a recording;
   - the Editing keys in an app you use.
2. 🛠️ **Fix what testing finds**, one version at a time.
3. 🎉 **Free beta** with a few friends.
4. ⏸️ **Later:** Play Store and Microsoft Store listings, accounts, payments.

## Ideas for after testing (brainstorm, 21 November 2026)

Best first, by how much they help for how little work:

1. 🔔 **"Update available"**, only if turned on: done (0.11.0).
2. 💾 **Automatic deck backups** with Restore: done (0.9.0).
3. 📱 **"Add to home screen"** for the phone page: done (0.7.0), and the website installs as an app.
4. 🔊 **Sound board** with your own sound files: done (0.7.0).
5. 🎚️ **Volume sliders** on the phone: tried in 0.10.0, removed in 0.14.1 at your request.
6. 🧭 **Key search** in the editor: done (0.9.0).
7. 🌐 **Hindi**: the phone page is done (0.14.0); the rest waits until launch (owner).
8. 💬 **Kick chat**: done (0.13.0), unofficial, can break.
9. 🖼️ **Scene pictures** on scene keys, off unless turned on: done (0.12.0).
10. 🧑‍🤝‍🧑 **Two phones, two jobs:** done (0.13.0), Look › This phone shows.

## Where to look

| What | Page in this Studio |
| --- | --- |
| Every module and its steps | Modules |
| What you asked for, and what was done | Handoff |
| Why things are the way they are | Decisions |
| The 7 stages | Roadmap |
