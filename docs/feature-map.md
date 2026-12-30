# Feature map: a control deck for streaming and work

The owner's direction (20 November 2026): OBS is one part, not the whole. The phone becomes a deck for everything on the laptop: streaming, meetings, editing, everyday shortcuts. Pages you swipe through, keys that run several steps, setups for different purposes, and easy import and export.

What doesn't change: the safety net (Panic, Mic Guard, pre-stream check) stays free forever; nothing leaves the laptop and phone; the phone can't create keys that run programs; we say only what we measured.

## Which module each feature is in (plan 6.35)

Every feature below belongs to one module; a module off hides its features on the PC and the phones, never deleting them. Action packs: OBS, vertical, Streamlabs and vMix are Streaming; meetings, work and presenting are Work and meetings; gaming is Gaming; editing is Editing; laptop, clocks, Elgato, Home Assistant, Philips Hue and Voicemeeter are Everyday; the sound action is Sounds; steps, folders and routines are Core. The safety net (section 4) is Safety.

| Module | What it holds | Can be off |
| --- | --- | --- |
| Core | Keys, pages and decks; pairing and phones; Home, Settings, look and profile; steps, folders, routines | No |
| Safety | Panic and Undo, Mic Guard (its own switch), the check before going live. Free forever | No |
| Streaming | OBS Studio (scenes, recording, replay, vertical), vMix and Streamlabs, tally light, Preview and Levels; its own pages in the sidebar, each with its switch: Show plan, Chat (with chat on your screen), Giveaway and Chapters | Yes |
| Sounds | Sound pads and groups, volumes, fades, Stop all, the phone's Sounds tab | Yes |
| Gaming | The mini deck over games, the mic light, the Gaming deck | Yes |
| Work and meetings | Meeting keys (mute, camera, leave), work and presenting keys, Focus and the desk sign, alerts by the clock | Yes |
| Editing | Shortcuts for editing apps, the Editing deck | Yes |
| Everyday | Keyboard shortcuts, app launchers, media and volume, Voicemeeter, Elgato lights, Home Assistant, Philips Hue, clocks | Yes |

## Personal, not one size fits all

People use a deck in very different ways, and the list keeps growing: streaming, meetings, editing, presenting, studying, gaming, music, home. So the app doesn't pick from a fixed set of user types. It builds a setup around each person, and learns more about how they use it, all on their own laptop.

### Starting points (a catalogue that grows)

| Starting point | How people use it | What it sets up first |
| --- | --- | --- |
| Streaming | Live, with safety first | Scenes, mic, Panic, Mic Guard, clips (OBS) |
| Meetings | Calls and focus | Mute, camera, hand, leave for Teams, Zoom, Meet; mute the mic everywhere |
| Work | Shortcuts and snippets | Copy, paste, snippets, apps, files, chat shortcuts |
| Everyday | Small comforts | Music, volume, apps and websites, timers |
| Editing | Speed in one app at a time | Shortcut sets for editing apps |
| Presenting | Slides hands-free | Next, previous, black screen, talk timer |
| Gaming | Talk and clip while playing | Discord mute and deafen, save a clip, music |
| More to come | Studying, music making, smart home… | Each one is a data file: adding one needs no new code |

Each starting point is a **template file** in a catalogue: its name, words, icon, the packs it uses, its starter pages, the cards it puts on Home, and the apps that hint at it. Adding a new kind of user means adding one file.

### How it becomes personal

1. **You tell it.** The first time, it asks "What will you use it for?" and you pick any number of starting points. Each becomes a profile you can change. You can add more any time.
2. **It looks around, if you allow it.** It checks which apps are installed or running on this laptop (names only) and suggests: "Teams and OBS found: add their keys?". It never reads what's inside them.
3. **It adapts to you.** It counts which keys you press, on this laptop only, and suggests: move your favourites to the first page, make a Favourites page, tidy keys you never use. It always asks; it never moves anything by itself.
4. **It follows what you're doing, if you switch it on.** Profiles change by themselves: Meetings when Teams comes to the front, Gaming when a game does, Streaming while you're live, Work during your working hours.
5. **You shape how it looks.** Key size and how many fit, the bar on the left or right hand, a colour per profile, bigger text, stronger contrast, buzz or no buzz.
6. **Home fits you.** A streamer sees live status and Panic; someone in meetings sees the mic and the call; everyday use shows music and timers. Home is built from the cards of the profiles you use.

### Rules for personal features

- Everything stays on the laptop and phone. Nothing about how you use it is ever sent anywhere.
- Each personal feature can be switched off, and what it learned can be cleared, in one place.
- It reads app names, never window contents, never what you type.
- Suggestions are suggestions: the app asks before changing your deck.
- OBS is just one pack: someone who never streams never sees an OBS warning.

Status: **Done** = in the app now · **Next** = being built · **Planned** = designed, not built · **Later** = needs the owner's decision or an outside account.

## 1. The deck

| Feature | What it means | Status |
| --- | --- | --- |
| Pages | Named pages of keys | Done |
| Swipe between pages | Swipe left and right like a photo gallery; dots show where you are; as many pages as you like; the phone remembers the page per deck | Done |
| Folders | A key that opens its own pages of keys, with a Back key (and the phone's Back button). One level deep, up to 10 pages | Done |
| Profiles (decks) | Whole decks for different purposes: Streaming, Meetings, Work, Everyday, Presenting, Gaming. Switch from the phone's top bar or the laptop's Deck page | Done |
| Key looks | A colour (six, never green, red or yellow) and an icon per key, picked in the editor | Done |
| Look on this phone | Key size (small, medium, large), bigger text, Panic on the left or right, high contrast, buzz on or off; kept on each phone | Done |
| Toggle keys | Two states (Mic on / Mic off), showing the state OBS or Windows confirms | Done for OBS mute and show/hide; more planned |
| Multi-step keys | One tap runs several steps in order, with waits between ("Go live": scene, wait, unmute, start stream). The phone shows "Step 2 of 4"; a failing step stops the rest; Panic stops a running key | Done |
| Hold to use | Keys that must be held (End stream, Leave a call), set by the action registry | Done |
| Tap and hold | A tap does one thing, holding does another; two taps can do a third | Done (9.5): a key's long press and two taps, each its own job |
| Timer and counter keys | A countdown or a tally shown on the key itself | Done (9.5): Counter, Stopwatch and Countdown keys, counted on the key (untested on Windows) |
| Deck in a web browser | A tablet, an iPhone or a second computer pairs from Phones › Add a phone › Use a web browser and gets the deck in its browser, home network only | Done (9.19): pairing, sign in, keys, pages, folders, pictures, hold, long press, double tap, profiles, Panic. Not tried on a real tablet yet |
| Values on keys | A named value a key sets, adds to or shows, and a step that runs only if a value is something | Done (9.18): Set words, Add to a value, Words on a key and Only if a value… |
| Automatic profile | A deck comes up when a chosen program comes to the front (opt-in, reads only the program's file name), and the live deck while streaming, with the deck from before coming back | Done (Windows part untested) |

## 2. What keys can do: action packs

Each pack is a set of actions defined once (name, fields, icon, rules) and used everywhere: the editor, the phone, the settings file, the checks.

| Pack | Actions | Status |
| --- | --- | --- |
| OBS | Scene · mute · show/hide · stream and recording · save replay | Done |
| OBS, more | Volume up/down (3 dB, never above 0) · filter on/off (picked from the source's filters) · Studio Mode on/off and transition · virtual camera · pause recording · Mark this moment (chapter) | Done |
| Languages | The phone app in English or Hindi (Look › Language); the PC app and website next | Done for the phone (0.41.0) |
| Two phones, two jobs | Each phone shows everything, or only keys, chat or sounds; the bottom bar stays on all | Done (0.13.0) |
| Scene pictures | A small picture of each scene on its key, from OBS, off unless turned on in Look | Done (0.12.0) |
| OBS, more still | Back to the last scene · replay buffer on/off · a volume at one level · a transition · play or stop a media source · refresh a browser source · change text on stream · a picture of the stream | Done (9.28) |
| Sound board on keys | Play one, play a random one from a group, stop all | Done (9.28) |
| The PC itself | Sleep, Restart, Shut down (held; never while live or recording; 15 seconds to change your mind) · hold a shortcut · switch to a deck · show a message · clock · pick at random | Done (9.28) |
| Browser and video | Back, forward, reload, tabs, full screen · YouTube's play, 10 seconds back or on, captions, speed, next | Done (9.28) |
| Coding | VS Code and Cursor: commands, go to a file, terminal, run, stop, tidy, comment, find, side bar | Done (9.28) |
| Easier to see and hear | Magnifier, live captions, voice typing, Narrator | Done (9.28) |
| Vertical stream | With the Aitum Vertical plugin: vertical scenes, go live, end (hold), record, save a clip; vertical status on the phone; a Vertical page in new decks | Done (untested on real OBS) |
| All scenes | Every OBS scene gets a key (no limit); scenes added later are offered on the Deck page | Done |
| Laptop | Shortcut keys · open app or website · music keys · play a sound (your own files) · sound board page with volume per sound, into OBS | Done |
| Laptop, more | Type a text · copy · paste · open a file or folder · show desktop · lock · screenshot · clipboard history · tabs and windows | Done |
| Macros | A key's steps: hold keys down, let keys go (never left held), repeat the steps above (2 to 20), only if a program is in front or open. No recorder | Done (untested on Windows) |
| Key types | Counter, stopwatch and countdown on the key · app volume and mute (one program) · choose sound output (Windows 11) · shrink, hide all and close windows | Done (untested on Windows) |
| Other streaming apps | vMix (any function, its web API) · Streamlabs Desktop (scene, stream, recording, replay, its remote control and token). Meld Studio: a WebSocket on the laptop after all, port 13376 (planned: 6.69) | Done (untested with the real apps) |
| Apps with no account | VoiceMeeter (mute, louder, quieter) · Elgato light (on/off, brighter, dimmer) · Home Assistant (any service, PC only) · Philips Hue (a room or every light: on, off, on/off, brighter, dimmer, a scene; paired with the bridge's button) · Spotify through the music keys | Done (untested with the real apps) |
| Laptop, more still | Mute the laptop's mic everywhere · system volume to a level | Done: mute everywhere; the PC's or one app's volume to a level (9.28) |
| Meetings | One set of keys for the call you're in (Zoom, Meet, Teams, Discord): mute, camera, raise hand, share screen, chat, leave (hold); answer or decline in Teams, record in Zoom. Brings the app to the front, then presses its own shortcut, so no account is needed | Done (untested on Windows) |
| Editing apps | Shortcut sets for popular editors: cut, ripple delete, add marker, play/pause, undo, export | Done (the Editing deck) |
| Presenting | PowerPoint and Google Slides: start, start from this slide, next, previous, black screen, end | Done (untested on Windows) |
| Presenting, more | A talk timer | Planned |
| Gaming | Discord mute and deafen (no window change, so the game keeps focus), save a clip with OBS or with Windows' Game Bar, record and picture the game | Done (untested on Windows) |
| Work chat | Slack: jump to a chat, all unreads, set a status, huddle | Done (untested on Windows) |
| Text | Snippets with today's date or time filled in | Planned |
| Media | Spotify and other players through the media keys | Done |
| Live chat, no account | Twitch, YouTube and Kick chat read with no account and shown on the phone in one list (YouTube and Kick: unofficial) | Done (0.13.0) |
| Services with an account | Twitch and YouTube markers, Slack status, Spotify, smart lights | Later: each needs the owner's decision on accounts and privacy |

## 2b. Ideas from outside the box

| Idea | What it means | Status |
| --- | --- | --- |
| Live scene pictures on keys | A scene key shows a small, slowly refreshed picture of that scene (OBS's own screenshot request), so you see what you're switching to | Done (off until turned on in Look) |
| Mark this moment | One tap adds a chapter mark to the recording (OBS's record chapter request), so editing later is quick | Done |
| Tablet layout | Bigger keys on a tablet, and bigger keys on any page with only a few, chosen automatically; on a tablet held sideways, side panels for Live (the stream's figures and warnings), Chat and Work | Done (Live panel 7.6, untried on a real tablet) |
| Stream health warnings | While live, a warning on the phone, the tray and the widget when OBS drops frames, the sending speed falls well below usual, or OBS loses the stream server | Done (7.5, untried on a real stream) |
| Watch deck | A Wear OS watch app: Panic held on purpose, the mic and the first six keys, through the phone | Done (7.7, untried on a real watch) |
| Starter sounds | A few original sounds for the soundboard, made once with ElevenLabs (owner's account) and shipped as files; only if the account's plan allows commercial use. Never meme or copyrighted sounds | Later |
| A plugin inside OBS | Not needed: the OBS panel (Docks › Custom Browser Docks) does the job. A real plugin would be GPL in its own repository (decision of 15 November) | Replaced by the panel |

## 3. Setting it up

| Feature | What it means | Status |
| --- | --- | --- |
| Deck editor on the laptop | Change keys, pages and Panic | Done |
| Action library | Pick an action from a searchable list grouped by pack, instead of a drop-down | Done (6.31): search and group in one row, a count of matches, each action with its icon |
| Multi-step editor | Add, reorder and remove steps; add a wait | Done |
| Import and export | Save a deck, or all of them, as one file; add decks from a file after a preview that names keys which open or type things, keys whose files are missing, and new names | Done |
| Templates | Ready-made decks from the catalogue (`project_control/templates/`): Streaming (from your OBS scenes), Recording videos, Meetings, Work, Study, Coding, Browser and YouTube, Presenting, Editing (from the editors on this PC), Gaming, Games and scores, Everyday. Asked on first run ("What will you use it for?") and from **+ Add a deck** | Done |
| Backups | Two automatic backups (the newest and the one before), and every one you make with Back up now, kept until you delete it; Restore and Delete on each, on the laptop | Done (0.73.0, plan 6.75a) |
| Tools in the phone's dock | Up to two of Sounds, Chat, Preview, Plan, Focus, Levels beside the mic and Panic; on its side the dock goes left or right (plan 5.8) | Done |
| Deck page panels | Beside or under the phone picture on the PC: Sounds and Before you go live; Panels picks which (plan 6.10; What happened left in 6.14) | Built; to be removed (plan 6.90, the owner's 12 Dec wish): Sounds has its own page and the check is on Home |
| Your picture | Picked on the PC in Settings › Profile, shown round beside the deck's name on phones; with none, the first letter of your name in your colour (plan 5.3) | Done |
| Find a key | Search every page and folder of a deck from the Deck page | Done (0.9.0) |
| Update note | "A new version is out" on Home, only when turned on in Settings › Updates | Done (0.11.0) |

Pricing stays on hold until the owner has tested the free app (owner's call). That includes how many pages and profiles the free version has.

## 4. Safety net (free forever)

| Feature | Status |
| --- | --- |
| Panic and Undo, on the phone, the tray, Ctrl+Alt+P and inside OBS | Done |
| Mic Guard: talking while muted, a silent mic, a mic that is too loud while live, Check my mic | Done |
| Replay buffer warning while live | Done |
| Check connection, practice-mode warning | Done |
| Pre-stream check: a key that starts the stream waits while the mic is muted or silent, the break scene is on air, the replay buffer is off, Mic Guard is off or it's practice mode; one-tap fixes; Go live anyway | Done |

## 5. Help and website

| Feature | Status |
| --- | --- |
| Download page, illustrated install guide, What's new | Done |
| Docs: how to do each thing, one short page per task | Done |
| Android app: its own QR scanner; a camera scan on Android offers "Open in the app" (the browser if not installed); home-network laptops only | Done (untested on a phone) |
| First-run tour in the app (five steps on the real controls) and the phone's "How your deck works" | Done |

## How it is built (for the code)

- **Action registry** (`core/actions/` once built): one small definition per action type. Settings validation, the runner, the editor's forms and the phone's icons all read from it, so a new action is one file plus a test.
- **Settings version 2:** profiles → pages → keys, keys with a type (action, toggle, multi-step, folder) and steps. Version 1 files convert by themselves; the old file is kept as a backup.
- **Meeting apps:** bring the app's window to the front, then press its shortcut. Nothing is read from the meeting.
- **Micro controls** (`core/registry.py`, `_MICRO`): each one is a fixed shortcut, the windows it needs in front (`program.exe`, or `browser.exe|words in the title` for web apps), and whether it must be held. If the app isn't open, nothing is pressed and the phone says so. The Windows side is `system/win/laptop.py` (`focus_app`, `hotkey`, `type_text`, `lock`).
- **Accounts and online services** stay out until the owner decides (CLAUDE.md: code first, no accounts or backend yet).

Wireframes for the new screens: [design/wireframes.md](design/wireframes.md).
