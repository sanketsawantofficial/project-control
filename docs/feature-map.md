# Feature map: a control deck for streaming and work

The owner's direction (20 November 2026): OBS is one part, not the whole. The phone becomes a deck for everything on the laptop: streaming, meetings, editing, everyday shortcuts. Pages you swipe through, keys that run several steps, setups for different purposes, and easy import and export.

What doesn't change: the safety net (Panic, Mic Guard, pre-stream check) stays free forever; nothing leaves the laptop and phone; the phone can't create keys that run programs; we say only what we measured.

Status: **Done** = in the app now · **Next** = being built · **Planned** = designed, not built · **Later** = needs the owner's decision or an outside account.

## 1. The deck

| Feature | What it means | Status |
| --- | --- | --- |
| Pages | Named pages of keys | Done |
| Swipe between pages | Swipe left and right like a photo gallery; dots show where you are; as many pages as you like | Next |
| Folders | A key that opens a page of its own keys, with a Back key | Next |
| Profiles | Whole decks for different purposes: Streaming, Meetings, Editing, Everyday. Switch from the phone's top bar | Next |
| Key looks | Colour, icon and label size per key | Planned |
| Toggle keys | Two states (Mic on / Mic off), showing the state OBS or Windows confirms | Done for OBS mute and show/hide; more planned |
| Multi-step keys | One tap runs several steps in order, with waits between ("Start stream": scene, unmute, start recording) | Next |
| Tap and hold | A tap does one thing, holding does another | Planned |
| Timer and counter keys | A countdown or a tally shown on the key itself | Planned |
| Automatic profile | Switch profile when a game or Teams comes to the front of the laptop (opt-in, reads only which app is in front) | Later |

## 2. What keys can do: action packs

Each pack is a set of actions defined once (name, fields, icon, rules) and used everywhere: the editor, the phone, the settings file, the checks.

| Pack | Actions | Status |
| --- | --- | --- |
| OBS | Scene · mute · show/hide · stream and recording · save replay | Done |
| OBS, more | Volume up/down · filters on/off · studio mode · virtual camera · pause recording · screenshot · transitions | Planned |
| Laptop | Shortcut keys · open app or website · music keys · play a sound (your own files) | Done |
| Laptop, more | Type a text snippet · copy · paste · open a file or folder · system volume · mute the laptop's mic everywhere · show desktop · lock | Next |
| Meetings | Microsoft Teams, Zoom, Google Meet, Discord: mute, camera, raise hand, share screen, leave. Uses each app's own keyboard shortcuts, so no account is needed | Next |
| Work chat | Slack and Teams: jump to a chat, set a status message by shortcut | Planned |
| Text | Snippets with today's date or time filled in | Planned |
| Media | Spotify and other players through the media keys | Done |
| Services with an account | Twitch and YouTube chat and markers, Slack status, Spotify, smart lights | Later: each needs the owner's decision on accounts and privacy |

## 2b. Ideas from outside the box

| Idea | What it means | Status |
| --- | --- | --- |
| Live scene pictures on keys | A scene key shows a small, slowly refreshed picture of that scene (OBS's own screenshot request), so you see what you're switching to | Planned |
| Mark this moment | One tap adds a chapter mark to the recording (OBS's record chapter request), so editing later is quick | Planned |
| Tablet layout | More keys per page on a tablet or a big phone, chosen automatically | Planned |
| Starter sounds | A few original sounds for the soundboard, made once with ElevenLabs (owner's account) and shipped as files; only if the account's plan allows commercial use. Never meme or copyrighted sounds | Later |
| A plugin inside OBS | Not needed: the OBS panel (Docks › Custom Browser Docks) does the job. A real plugin would be GPL in its own repository (decision of 15 November) | Replaced by the panel |

## 3. Setting it up

| Feature | What it means | Status |
| --- | --- | --- |
| Deck editor on the laptop | Change keys, pages and Panic | Done |
| Action library | Pick an action from a searchable list grouped by pack, instead of a drop-down | Next |
| Multi-step editor | Add, reorder and remove steps; add a wait | Next |
| Import and export | Save a profile, or everything, as one file; load it on another laptop or share it | Next |
| Templates | Ready-made profiles to start from: Streaming starter, Teams meetings, Zoom meetings, Video editing, Everyday | Next |
| Automatic backups | A copy of the settings before every change, kept on the laptop | Planned |

Pricing stays on hold until the owner has tested the free app (owner's call). That includes how many pages and profiles the free version has.

## 4. Safety net (free forever)

| Feature | Status |
| --- | --- |
| Panic and Undo, on the phone, the tray, Ctrl+Alt+P and inside OBS | Done |
| Mic Guard: talking while muted, silent mic, Check my mic | Done |
| Replay buffer warning while live | Done |
| Check connection, practice-mode warning | Done |
| Pre-stream check | Planned |

## 5. Help and website

| Feature | Status |
| --- | --- |
| Download page, illustrated install guide, What's new | Done |
| Docs: how to do each thing, one short page per task | Next |
| First-run tour in the app | Planned |

## How it is built (for the code)

- **Action registry** (`core/actions/` once built): one small definition per action type. Settings validation, the runner, the editor's forms and the phone's icons all read from it, so a new action is one file plus a test.
- **Settings version 2:** profiles → pages → keys, keys with a type (action, toggle, multi-step, folder) and steps. Version 1 files convert by themselves; the old file is kept as a backup.
- **Meeting apps:** bring the app's window to the front, then press its shortcut. Nothing is read from the meeting.
- **Accounts and online services** stay out until the owner decides (CLAUDE.md: code first, no accounts or backend yet).

Wireframes for the new screens: [design/wireframes.md](design/wireframes.md).
