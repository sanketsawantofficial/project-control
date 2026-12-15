# Design

## Design rules: start here (plan 10.15)

Both apps and the website follow one set of rules, so they feel like one product. Read them in this order:

1. [system.md](system.md): the style guide. Colour, type, spacing, corners, buttons, states, icons, pop-ups and where actions live, with a do and don't list.
2. [tokens.json](tokens.json): every size and spacing value. A test fails if an app carries another value.
3. [../brand.md](../brand.md): the name, the voice and the words we use and don't.
4. [../strings.md](../strings.md): every word in both apps, made from the code. A test flags words that break the voice rules.
5. [sizes.md](sizes.md): how screens fit every size and rotation.
6. [build-guide.md](build-guide.md): the final designs in detail, for building a new screen.


## The final designs (27 November 2026)

Every screen of the phone app, the PC app and the website, drawn in the design canvas (https://claude.ai/artifact/8XmHUcAbs4sEJhwgt5X4C7, a claude.ai artifact). Everything code needs from it is in [build-guide.md](build-guide.md); the work, one module per screen, is in [modules.md](../modules.md) (modules 38 to 82). The screens below are what is built today; they change module by module.

## Screens as built

These are the design record now: the real screens, retaken by `npm run pc-shots` and `npm run phone-shots` whenever a screen changes: the PC's in `docs/design/pc/`, the phone's in `site/public/img/` and `docs/design/phone/`.

| File | Screen | Module |
| --- | --- | --- |
| app-phones.jpg | Phones: QR code, "Don't show this on stream", paired phones with Rename and Remove | 2 |
| deck.jpg, small.jpg, list.jpg | The phone deck in the final design (0.24.0): the deck's name, the live strip (LIVE, time on air, mic), pages in one bar, keys with their state in words, Levels, the bar; Medium, Small and List keys | 3, 27, 41 |
| pictures.jpg, hindi.jpg | Scene pictures filling their keys; the deck in Hindi | 41 |
| deck.jpg, panic.jpg | The bottom bar: Mic, pinned keys, Undo, Panic; after Panic: mic muted, break scene, Undo ready | 4, 21 |
| mic-guard.jpg, app-micguard.jpg | Mic Guard: the red full screen with Unmute now / I meant it; the laptop's switch and Check my mic | 5 |
| dock.jpg | The panel inside OBS: Panic, Undo and Mic Guard in a narrow dock | 7 |
| work.jpg, meetings.jpg | Work and Meetings decks: one action per key, with Mic everywhere on Everyday | 18, 19 |
| app-chooser.jpg | What will you use it for? Streaming, Meetings, Work, Everyday, Presenting, Gaming, Editing | 22, 23 |
| app-deck.jpg, app-bar.jpg | The deck editor and the phone's bottom bar | 12 |
| app-settings.jpg | Settings | 6 |

## The first design canvas

The first clickable canvas (https://claude.ai/artifact/SW1QQ9QyediMkxV4HqM2pe) came before the plan review of 15 November 2026 and still says "Deckhand". Its pictures were removed on 21 November 2026: the screens as built (above) replaced them.
