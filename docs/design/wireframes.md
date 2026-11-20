# Wireframes: the deck for streaming and work

Low-fidelity layouts for the new screens in [feature-map.md](../feature-map.md). Colours, words and sizes follow [brand.md](../brand.md): keys at least 96 px tall, tap targets 44 px, never colour alone. Real screens replace these as each module is built.

## Phone: the deck, version 2

```
┌──────────────────────────────┐
│ ● Live 1:02:04     Streaming ▾│  ← profile chip: tap to switch profile
├──────────────────────────────┤
│ ┌──────────┐ ┌──────────┐     │
│ │ ▭        │ │ ▭        │     │
│ │ Gameplay │ │ BRB      │     │  ← keys: icon, label, state line
│ │ On air   │ │          │     │
│ └──────────┘ └──────────┘     │
│ ┌──────────┐ ┌──────────┐     │
│ │ ▤ ›      │ │ ⚡ 3      │     │  ← folder key (opens a page)
│ │ Sounds   │ │ Go live  │     │  ← multi-step key (3 steps)
│ └──────────┘ └──────────┘     │
│ ┌──────────┐ ┌──────────┐     │
│ │ 🎙        │ │ ✂        │     │
│ │ Mic      │ │ Clip     │     │
│ │ On       │ │          │     │
│ └──────────┘ └──────────┘     │
│        ●  ○  ○  ○             │  ← page dots; swipe left/right
├──────────────────────────────┤
│ [ Mic on ]  [ Undo ]  [Panic] │  ← fixed bar, same on every page
└──────────────────────────────┘
```

- Swiping moves one whole page; the page name shows for a moment in the middle.
- Inside a folder, the first key is **‹ Back**, and the dots show the folder's pages.
- Profile chip opens a sheet: Streaming · Meetings · Editing · Everyday, each with its icon.

## Phone: Meetings profile

```
┌──────────────────────────────┐
│ Teams call            Meetings ▾│
├──────────────────────────────┤
│ [ 🎙 Mute    ] [ 📷 Camera  ]   │
│ [ ✋ Hand    ] [ ⧉ Share   ]   │
│ [ 💬 Chat   ] [ ⏻ Leave   ]   │  ← Leave needs a hold, like End stream
├──────────────────────────────┤
│ [ Mic on ]  [ Undo ]  [Panic] │
└──────────────────────────────┘
```

## Laptop app: deck editor, version 2

```
┌────────┬─────────────────────────────────────────────┬────────────────────┐
│ Home   │ Deck            Profile: [Streaming ▾]  Save │ Action library     │
│ Phones │ ┌Main┐ Sounds  Meetings  + page              │ [ search…        ] │
│ Deck ● │ ┌────┐┌────┐┌────┐┌────┐                     │ ▸ OBS              │
│ Mic    │ │    ││    ││    ││ +  │                     │ ▸ Laptop           │
│ In OBS │ └────┘└────┘└────┘└────┘                     │ ▾ Meetings         │
│ Check  │ ┌────┐┌────┐┌────┐                           │    Teams: mute     │
│ About  │ │    ││    ││    │                           │    Teams: camera   │
│        │ └────┘└────┘└────┘                           │    Zoom: mute      │
│        │                                             │ ▸ Text             │
│        │ Panic steps ...                              │ ▸ Media            │
└────────┴─────────────────────────────────────────────┴────────────────────┘
```

- Pick a key, then pick an action from the library on the right (click; drag later).
- A key's panel shows its type: **One action · Multi-step · Toggle · Folder**.

## Laptop app: multi-step key

```
┌ Key: Go live ───────────────────────────────┐
│ Label [ Go live          ]  Icon [⚡]        │
│ Type  ( ) One action  (•) Multi-step         │
│                                              │
│ 1  Switch scene: Starting soon      ↑ ↓ ✕   │
│ 2  Wait 3 seconds                   ↑ ↓ ✕   │
│ 3  Unmute: Mic/Aux                  ↑ ↓ ✕   │
│ 4  Start stream                     ↑ ↓ ✕   │
│ [+ Add step]  [+ Add wait]                   │
│                                [ Done ]      │
└──────────────────────────────────────────────┘
```

## Laptop app: profiles, import and export

```
┌ Profiles ───────────────────────────────────────────────┐
│ ● Streaming   12 keys · 3 pages     [Use] [Rename] [⋯]  │
│ ○ Meetings     6 keys · 1 page      [Use] [Rename] [⋯]  │
│ [+ New profile]  [+ From a template]                    │
│                                                         │
│ [Export this profile…]  [Export everything…]  [Import…] │
└─────────────────────────────────────────────────────────┘

┌ Templates ──────────────────────────────────────────────┐
│ [Streaming starter] [Teams meetings] [Zoom meetings]    │
│ [Video editing]     [Everyday]                          │
│ Each shows a preview of its keys before you add it.     │
└─────────────────────────────────────────────────────────┘
```

- Import shows what's in the file first and never runs anything until saved. A file with keys that open apps or press shortcuts says so, plainly, before you add it.

## Website: Docs

```
┌ Top bar: logo · The app · Docs · Install guide · Download ┐
├──────────────┬─────────────────────────────────────────────┤
│ [search…]    │ Make a key that runs several steps          │
│ Getting      │ 1. In the app: Deck › Edit deck …           │
│  started     │ [picture]                                   │
│ The deck     │ 2. …                                        │
│ OBS          │                                             │
│ Meetings     │ Related: Folders · Profiles                 │
│ Profiles     │                                             │
│ Import/export│                                             │
│ Fixes        │                                             │
└──────────────┴─────────────────────────────────────────────┘
```

## Laptop app: "What will you use it for?" (first run)

```
┌ Welcome ──────────────────────────────────────────────────────┐
│ What will you use your deck for?  Pick any; change it later.   │
│                                                               │
│ [▣ Streaming ]  [▣ Meetings ]  [▢ Work ]  [▢ Everyday ]        │
│ [▢ Editing   ]  [▢ Present  ]  [▢ Gaming ]                     │
│                                                               │
│ We'll add a starting profile for each. Streaming needs OBS;   │
│ the others don't.                         [ Continue → ]       │
└───────────────────────────────────────────────────────────────┘
```

## Laptop app: Home without OBS (a work-only setup)

```
┌────────┬──────────────────────────────────────────────┐
│ Home ● │ Home                       Profile: Meetings ▾│
│ Phones │ ┌──────────────────────────────────────────┐ │
│ Deck   │ │ Your deck is ready      1 phone connected │ │
│ Profiles│ │ Meetings · 6 keys · Teams found          │ │
│ Check  │ └──────────────────────────────────────────┘ │
│ About  │ [ Phones ] [ Mic: on ] [ Profile: Meetings ]  │
│        │ No OBS warnings: this profile has no OBS keys │
└────────┴──────────────────────────────────────────────┘
```

## Phone: Everyday profile

```
┌──────────────────────────────┐
│ 21:40              Everyday ▾ │
├──────────────────────────────┤
│ [ ⏯ Play   ] [ ⏭ Next     ]   │
│ [ 🔉 Vol −  ] [ 🔊 Vol +   ]   │
│ [ ▣ Browser] [ ✉ Mail     ]   │
│ [ ⏱ 25 min ] [ ⏾ Lock     ]   │  ← timer key counts down on the key
│        ●  ○                   │
└──────────────────────────────┘
```

Icons above are placeholders; the app uses its own outline icons, never emoji.

## Laptop app: suggestions from what's on this laptop (opt-in)

```
┌ Set up for you ───────────────────────────────────────────────┐
│ We found these apps on this laptop (names only):              │
│  ▣ OBS Studio      → Streaming keys                           │
│  ▣ Microsoft Teams → Meetings keys                            │
│  ▢ DaVinci Resolve → Editing keys                             │
│ [ Add selected ]   [ Not now ]   Never look again ▢           │
└───────────────────────────────────────────────────────────────┘
```

## Phone: a suggestion after a week of use

```
┌──────────────────────────────┐
│ ✦ You use Clip, Mic and BRB  │
│   most. Put them on page 1?  │
│   [ Yes ]  [ Not now ]       │
└──────────────────────────────┘
```

## Laptop app: Personal settings

```
┌ Personal ────────────────────────────────────────────┐
│ Look at installed apps for suggestions   [ on  ]     │
│ Learn my favourite keys (on this laptop) [ on  ]     │
│ Switch profiles by themselves            [ off ]     │
│   Teams in front → Meetings · Game → Gaming          │
│   While live → Streaming · 9:00–17:00 → Work         │
│ [ Clear what it learned ]                            │
└──────────────────────────────────────────────────────┘
```
