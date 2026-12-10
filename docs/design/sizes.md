# Every size and rotation (plan 4.2)

How the apps fit every screen they'll meet, and the table both follow. Researched on 10 December 2026.

## What the standards and the best apps do

- **Material 3 window size classes** (Google's rule for Android layouts): width is *compact* under 600 dp (every phone upright), *medium* 600 to 839 (foldables, small tablets), *expanded* 840 and up (tablets, phones on their side are often here). Height is *compact* under 480 dp, which is every phone on its side: that is the case that needs its own layout, because the height runs out first. Source: [Material 3, window size classes](https://m3.material.io/foundations/layout/applying-layout/window-size-classes); [Android, use window size classes](https://developer.android.com/develop/ui/compose/layouts/adaptive/use-window-size-classes).
- **Fluent 2** (Microsoft's design system, for the PC app): breakpoints at 320, 480, 640, 1024, 1366 and 1920 px; navigation folds to icons below 1024, and content never stretches past a readable width on ultra-wide screens. Source: [Fluent 2, layout](https://fluent2.microsoft.design/layout).
- **Phone control decks** (Elgato's Stream Deck Mobile, Touch Portal): the grid of keys is the screen. Controls sit on one thin line or in a menu; in landscape the keys fill the height, and every key is whole: a cut-off key reads as broken.
- **Apps with a lot to show** (Discord, Spotify, Linear): one line of controls on top, tools behind one "More", anything live (a timer, a call) stays in sight as a small pill.

## The table

| Case | Size (dp) | Top | Keys | Bar |
| --- | --- | --- | --- | --- |
| Phone upright | width under 600 | One line: deck name (tap to pick a deck), More, Look. Tabs below | 3 across (Medium), 2 (Large); rows fill the height (5.1) | Bottom: Mic, pinned keys, Panic |
| Phone on its side | height under 480 | One line: deck name, the tabs, More, Look | 5 across; at least two full rows, never a cut-off key | A rail on the right, Panic at the bottom |
| Foldable, small tablet | width 600 to 839 | One line, tabs below | 4 to 5 across | Bottom |
| Tablet | width 840 and up | One line, tabs below | 5 to 6 across | Bottom; chat or the work panel beside the keys from 900 |
| PC window | 800 to 1023 px | Sidebar folds to icons (6.3) | As many as fit, keys at least 140 px wide | — |
| PC window | 1024 px and up | Full sidebar | The same; the page stops growing at 1600 px and centres | — |

Everywhere: tap targets at least 44 dp, keys at least 96 dp tall at Large and Medium (56 at Small and List), text that grows to 200% without cutting a state off (CLAUDE.md, UI rules).

## Checked with pictures

`PhoneShots.everySize` draws the deck at 320×568, 360×800, 393×873, 412×915, 480×1000, a foldable (673×841) and a tablet (800×1280), upright and on its side:

```bash
gradle -p phone :shared:jvmTest --tests '*PhoneShots*everySize*' --rerun -Ddeck.shots=<folder>
```

## Done so far

- **One line on top** (0.67.0): the tool chips (Preview, Plan, Focus, Levels) moved behind **More**; a running plan or focus timer stays on the line; the deck's name opens the deck picker; on its side the tabs join the same line. A phone on its side went from one half-cut row of keys to two full rows.
- Still to come: keys that grow to fill a tall phone (5.1), full screen (5.4), the PC's folding sidebar (6.3).

## Margins and width (plan 4.7)

| Where | Rule |
| --- | --- |
| PC page margins | 16 px under 640, 24 under 1008, 32 under 1440, 40 above (Fluent 2 breakpoints); `Theme.margin(width)` |
| PC page width | Content stops at 1240 px and centres past it (`Theme.side(width)`); Settings stays left at 960 |
| PC page gaps | 16 px between a page's blocks (the 4 px scale: 4, 8, 12, 16, 24, 32, 48) |
| Phone margins | 16 dp at the sides; 24 dp when the screen is 600 dp wide and 480 dp tall (Material 3 medium and expanded); 12 dp top and bottom (`windowMargin()`) |
