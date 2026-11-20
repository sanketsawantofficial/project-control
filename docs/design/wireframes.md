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
