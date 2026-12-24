# Style guide and brand guidelines

One set of rules for the PC app, the phone app and the website, so the three feel like one product (plan 4.18). It covers the mark, colour, type, spacing, corners, states, icons, pop-ups, where actions live, words, first run and accessibility, with a do and don't list at the end. This page says what the code does today; when the code changes, this page changes in the same pull request. Colours by value are in [build-guide.md](build-guide.md) (section 3); brand words and voice in [brand.md](../brand.md).

**The one token list is [tokens.json](tokens.json)** (plan 4.11): spacing, corners, the type scale, motion, the smallest tap target and the contrast targets. `tests/tokens.test.mjs` fails if the PC, the phone or the website carries a different value, or if a word in either app is sized by a raw number instead of the scale.

Where each platform keeps its tokens:

| Platform | File | Names look like |
| --- | --- | --- |
| PC app (Slint) | `pc/app/ui/theme.slint`, the looks in `pc/core/src/looks.rs` | `Theme.surface-1`, `Theme.radius-m`, `Theme.type-body`, `Theme.calm` |
| Phone app (Compose) | `phone/shared/.../ui/Midnight.kt` (colours), `Tokens.kt` (sizes), `Controls.kt` (the shared step slider and square button) | `Midnight.surface1`, `Radius.m`, `Space.x4`, `Type.body`, `Motion.QUICK` |
| Website (CSS) | `site/public/design.css` | `var(--surface-1)`, `var(--radius-m)`, `var(--space-4)`, `var(--type-body)` |

`tests/apps.test.mjs` fails if Midnight's colours differ between the three.

## Principles

1. **The content leads.** Keys, chat and sounds are what people came for. Everything around them is quiet: flat surfaces, one accent colour, no decoration that competes with a key's state.
2. **State is never guessed and never colour alone.** A key shows "On air" only after OBS confirms it, and red always comes with a word or an icon.
3. **One way to do a thing.** A button, a field, a tab and a panel look and behave the same on every screen and every platform.
4. **The easy path is the default.** Sensible settings out of the box; the rare and risky things go last, behind one clear question.
5. **Calm motion.** Short, soft movement that shows where something came from. It never delays a tap, and it stops completely with Reduce motion or Light effects.
6. **Light on old hardware.** No blur, no video, no heavy shadows; the PC window draws in software.

## Colour

Three layers: the raw values of a look, the **meaning tokens** every part uses, and the looks, which change only the values. A part never names a raw colour. The only fixed colours are the white behind a QR code (scanners need it) and Slint's badge on the website.

| Meaning | PC | Phone | Website |
| --- | --- | --- | --- |
| Page behind everything | `bg` | `bg` | `--bg` |
| Cards, a raised card, pressed or chosen | `surface-1`, `surface-2`, `surface-3` | `surface1`, `surface2`, `surface3` | `--surface-1` … `-3` |
| Edges: hairline, key edge, edge that must show | `line`, `line-2`, `line-strong` | `line2` | `--line`, `--line-2`, `--line-strong` |
| Words: main, second, hint | `text`, `text-2`, `text-3` | `text`, `text2`, `text3` | `--text`, `--text-2`, `--text-3` |
| The one main action | `accent`, `accent-hi`, `accent-lo`, `accent-soft` | `accent` | `--accent` … |
| Links and Back | `link`, `link-hover` | `link` | `--link` |
| Live, on air, muted | `live`, `live-text`, `live-soft`, `live-line` | `live`, `liveText`, `liveLine` | `--live` … |
| On, ready, saved | `ok`, `ok-text`, `ok-line` | `ok`, `okText`, `okLine` | `--ok` … |
| Check this | `warn`, `warn-text` | — | `--warn` … |
| Behind a dialog or sheet; a dialog; shadows | `scrim`, `dialog`, `shadow`, `shadow-soft` | `scrim` | `--shadow-1`, `--shadow-2` |
| Keyboard focus | `focus` | — | `--focus` |

Rules:

- **Red, green and amber keep their meaning in every look**: red is live, on air, muted and Panic; green is on; amber is a warning. No key colour may be red, green or yellow.
- **Words reach 4.5:1** (WCAG AA) against the surfaces they sit on, edges that must show 3:1, links 7:1. **Body text reaches 7:1** (AAA): the main and second words on the page and on cards. `pc/app/tests/looks.rs` and `tests/contrast.test.mjs` check every look.
- **One accent per screen** is the rule for the main button. A second important action is a plain button.

## The looks

Chosen in Settings › Look on the PC. With "Use on phones too" on, phones take the accent and contrast, and a dark look's surfaces.

| Look | Feel | On phones |
| --- | --- | --- |
| **Midnight** | Deep violet-black, the start | Yes (the phone's own) |
| **Graphite** | Neutral grey | Surfaces and accent |
| **Deep sea** | Dark blue | Surfaces and accent |
| **Daylight** | Light grey and white, for bright rooms. Status words go darker so they still read, links are worked out per accent | Accent only; the phone has its own Light (below) |
| **Neon Coast** | A special look: dark teal with a sunset-pink accent, for evening streams. Picking it picks its accent, Coast pink; any accent can be chosen after | Surfaces and accent |

A new special look is a set: its own surfaces and, if it needs one, its own accent. It must pass the same contrast tests, keep red, green and amber, and use an original name, never another game's or brand's.

**Contrast** (Soft, Normal, High) moves the second and hint words closer to or further from the main words, on every look.

## Type

One scale on all three (plan 4.11). The PC's sizes grow and shrink with Settings › Look › Text size (90 to 150%). At 135 and 150%, boxes with a set width get wider with their words (`Theme.room`).

| Token | Size | Use | Weight |
| --- | --- | --- | --- |
| `caption` | 12 | Hints, small labels, chips | 400–500 |
| `label` | 13 | A setting's hint, a list's second line | 400 |
| `body` | 14 | Body on the PC | 400 |
| `body-l` | 16 | Card titles, key names; body on the phone and the website | 600 / 400 |
| `subtitle` | 18 | Section titles | 600 |
| `title-s` | 20 | Dialog titles, the phone's deck name | 600 |
| `title` | 24 | Big numbers on cards | 600 |
| `title-l` | 28 | Screen titles | 600 |
| `display` | 40 | Timers and counts | 700 |

PC `Theme.type-body`, phone `Type.body` (`Type.bodyL`, `Type.titleS`…), website `var(--type-body)`. Bigger numbers (a countdown, a tally) set their own size. Numbers that change (timers, kbps) use the mono font.

### Text roles

Each kind of words has one role (plan 2.6), listed in `tokens.json` under `text` and checked by `tests/tokens.test.mjs`. Use the role; never give a `Text` its own size, weight and colour.

| PC (`parts.slint`) | Phone (`TextRole`) | Size, weight, colour | Use |
| --- | --- | --- | --- |
| `PageTitle` | `pageTitle` | title-l, 600, text | A page or screen title |
| `Subheading` | – | subtitle, 600, text | A section title |
| – | `headingS` | title-s, 600, text | A sheet or card title on the phone |
| `Heading` | `heading` | body-l, 600, text | A card title; a row name on the phone |
| `Strong` | – | body, 600, text | A row name on the PC |
| `Body` | `bodyL` | body (phone body-l), text | Main words |
| `Muted` | `muted`, `mutedL` | body (or body-l), text-2 | Words under a title |
| `LabelStrong` | – | label, 600, text-2 | A group name |
| `Label` | `label` | label, text-2 | Small words beside something |
| `Hint` | – | label, text-3 | A quiet hint |
| `Caption` | `caption` | caption, text-3 | The smallest words |

On the PC a role is a component that inherits `Text`, so `Hint { text: "…"; wrap: word-wrap; }` takes every other property. On the phone add to one with `copy()`: `TextRole.mutedL.copy(lineHeight = 24.sp)`. Corners on the phone are `Shapes.s`, `Shapes.m` and `Shapes.l`. On the website, every page's head, top bar and foot come from `src/components/` (`PageHead`, `Top`, `Foot`, `Brand`).

Light, dark or System (plan 4.20): the PC, the phone and the website each offer System (the default: follows Windows, Android or the browser, and changes when it does), Light or Dark. On the PC, System picks Daylight or AMOLED Black. The phone's choice is in Settings › Look › Colours; its Light uses Daylight's surfaces and status words, keeps the PC's accent and key style, darkens links until they read 7 to 1 and key colours until they read on a key, and turns the phone's bar icons dark. The website follows the browser, with a System / Light / Dark switch in the footer kept on that device only (`theme.js`, never sent anywhere); and with the button in the bar at the top; without scripts it follows the browser. The website has colours of its own, at the top of `site/public/site.css` (plan 3.12): white, warm grey and black with the one orange. The pictures of the apps on the website stay dark.

Fonts (plan 4.19): IBM Plex Sans for words and IBM Plex Mono for timers, the same on the PC app, the phone app and the website. The website's headings and big numbers are Host Grotesk (plan 3.12). They ship with each (the website serves its own copy, never from a font service). Words Plex has no letters for, like Hindi, fall back to the device's font. Instagram Sans was looked at and ruled out: Meta offers no licence to use it outside Instagram. Sentence case everywhere, never all capitals. A line of body text stays under about 80 characters.

## Spacing

A 4 px grid: every gap and padding uses its steps (plan 4.13 moved the last off-grid gaps, 6, 10 and 14, onto it). Only a 1 px hairline sits below it.

| Step | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Size | 4 | 8 | 12 | 16 | 20 | 24 | 32 | 48 |
| PC | `space-1` | `space-2` | … | | | | `space-7` | `space-8` |
| Phone | `Space.x1` | `Space.x2` | … | | | | `Space.x7` | `Space.x8` |
| Website | `--space-1` | `--space-2` | … | | | | `--space-7` | `--space-8` |

### Spacing by role (plan 4.17)

The same kind of box gets the same room everywhere (owner, 12 Dec). Pick the role, not a number. `tests/tokens.test.mjs` fails on a typed-in padding or gap in the PC window (`pc/app/ui`) or the phone's screens.

| Role | Size | PC | Phone |
| --- | --- | --- | --- |
| Inside a card, a Settings section, a stat-free panel | 20 | `Theme.pad-card` | `Space.x5` |
| A dialog's and a side editor's sides, and under their content | 24 | `Theme.pad-panel` | `Space.x6` |
| A dialog's and a side editor's header and footer, top and bottom | 16 | `Theme.space-4` | `Space.x4` |
| Inside a field, a drop-down and a big chip, left and right | 12 | `Theme.pad-field` | `Space.x3` |
| Inside a small chip or a tag | 8 | `Theme.pad-chip` | `Space.x2` |
| Between a label and the words under it | 4 | `Theme.gap-words` | `Space.x1` |
| Between an icon and its words; between buttons in a row | 8 | `Theme.gap-inline` | `Space.x2` |
| Between rows, fields and tiles in a group | 12 | `Theme.gap-row` | `Space.x3` |
| Between cards and groups on a page | 24 | `Theme.gap-group` | `Space.x6` |
| Around a page | 16 to 40 | `Theme.margin(width)` | 16 to 24 |

- A card inside a dialog or side editor is drawn flat (`Card { flat: true; }`): the panel already is the box, so there is no second box and no second padding.
- Dialogs come in two widths: 400 for a short question or a countdown, 460 for the rest. Side editors are 420 wide (less on a narrow window).
- Look tiles are squares, as many across as fit, at most 168 px.
- Text size: the PC offers 90 to 150 % and starts as big as Windows' own text size, the phone 100 to 200 % (for eyesight); both show the step as words and the number, "Large · 110%", with a small A and a big A at the slider's ends and a dot at each step. The words name steps, not percentages: Large is 110 % on the PC and 125 % on the phone. Rows grow with their words; nothing has a fixed height that words must fit.

- White space (plan 4.13): inside a card 20 px, a Settings section too (plan 4.17); between cards and groups on a page 24 px; a settings row at least 64 px tall; around a screen 16 to 40 px on the PC as the window grows, 16 to 24 dp on the phone.
- A group's label sits 20 dp below the group above it and 4 dp above its own controls on the phone, so each label clearly belongs to what follows.
- Related things sit closer than unrelated things: a label is 4–8 px from its field, a group 16–24 px from the next.

## Corners

| Size | Value | For |
| --- | --- | --- |
| Extra small (`radius-xs`, `Radius.xs`, `--radius-xs`) | 4 | Marks inside a control: a tick box, a swatch, a small badge |
| Small (`radius-s`, `Radius.s`, `--radius-s`) | 10 | Buttons, fields, chips, tabs |
| Medium (`radius-m`, `Radius.m`, `--radius-m`) | 16 | Keys, cards, list rows |
| Large (`radius-l`, `Radius.l`, `--radius-l`) | 20 | Dialogs, sheets, big panels |

**Corners follow padding** (owner, 12 Dec; plan 4.17): a box inside a rounded box, `gap` in from its edge, gets the outer corner minus the gap, never under 2: `Theme.nested(outer, gap)` on the PC, `nested(outer, gap)` on the phone. So the bar's buttons (8 in from a 20 tray) have 12, a segmented control's choice (4 in from 10) has 6, a drop-down's rows (4 in from 16) have 12, a look tile's preview (8 in from 16) has 8. A box with plenty of room inside a card (20 in from 20) keeps its own size from the table: the rule is for tight nests.

On the PC no corner is a raw number: it is one of these, or half the element's height (or width) for round ends and dots (`self.height / 2`). The picture of a phone on the Deck page keeps a phone's own corners as named sizes. Words and marks on a solid colour use `Theme.on-solid`. `tests/tokens.test.mjs` checks both.
| Round | half the height | Dots, switches, pills |

## Motion

| Token | PC | Website | Used for |
| --- | --- | --- | --- |
| Quick | `Theme.quick`, 120 ms | `--speed`, 120 ms | Hover and press: a background, a border |
| Calm | `Theme.calm`, 200 ms | `--calm`, 200 ms | Something that moves: the key panel sliding in, the keys making room |

- One easing everywhere: ease-out (things arrive fast and settle).
- **Reduce motion** and **Light effects** turn every duration to 0 on the PC; `prefers-reduced-motion` does the same on the website.
- Motion never delays a tap's answer: the action runs at once; the motion only follows.

## Drag and drop

Plan 7.1. A drag starts after 8 px of movement, so a click stays a click; the click after a drag does nothing. The item stays put but hidden, a copy follows the pointer with a shadow, the place it would land has an accent outline, and the others slide to make room (`Theme.quick`). In a list, a 2 px accent line shows the place. Every drag has a button that does the same (‹ ›, ↑ ↓): WCAG 2.2, 2.5.7.

## The mark

The KreZ mark (plan 4.35, owner 18 December 2026): a deck key with a shaded face and an orange status light, its white outline open at the bottom right where the owner's KZ sits (a K and a Z of slanted white bars with orange-to-amber sweeps, plan 4.16), always on its own black tile, in light looks too. At 40 px and under it draws a small version: a thicker outline, a bigger KZ and no light. Use the `Mark` part (PC `parts.slint`, phone `Mark.kt`), never a redrawn copy; sources and sizes in [logo/README.md](logo/README.md). Never recolour it, stretch it or put words inside the tile.

## Icons

- Outline, on a 24 px grid, a 1.8 px line with **round ends and round joins** (the Lucide style), on all three platforms.
- **No sharp corners** (owner, 11 Dec): where two straight lines meet, the corner is a small curve (2 on the 24 grid). After adding or drawing an icon, run `node scripts/round-icons.mjs`.
- 18–20 px in lists and buttons, 24 px on keys.
- The same action has the same icon everywhere. An icon alone always has a name for screen readers.

## States (plan 4.10)

Everything you can press shows six states, the same way in the PC app, the phone app and on the website. Things you can't press (a step on the home page, a stat) have no hover, so nothing looks clickable that isn't.

| State | How it looks | PC | Phone | Website |
| --- | --- | --- | --- | --- |
| Rest | Its own colour | | | |
| Hover | A shade lighter, or a stronger edge (switches) | `touch.has-hover` → `Theme.hover` | none (touch) | `:hover` |
| Pressed | A shade more (`surface-3`), or a slight dip | `touch.pressed` | the press ripple, keys dip | `:active` |
| Keyboard focus | A 2 px ring in the focus colour, only from the keyboard | `FocusRing` | system focus | `:focus-visible` |
| Picked, on, this page | White (near black in a light look) with a tick, or the lighter part of a bar, **and** a word or weight (never colour alone). Never the accent: that is for the one main action | `picked`, `on`, `selected` | `chosen` | `aria-current`, `aria-pressed` |
| Off (disabled) | Dimmed to 45 %, no clicks; say why nearby when it isn't obvious | `enabled: false` | `enabled = false` | `:disabled`, `aria-disabled` |

Every shared part on the PC has all six (Button, LinkButton, CloseButton, (i), Select, Check, Segmented, Switch, Slider, TextField); a new part copies one of them.

## Icon, name, description or tooltip (plan 4.9)

| Use | When | Examples |
| --- | --- | --- |
| **Icon alone, with a tooltip** | A symbol everyone knows, in a tight place, repeated often | × close, ⋯ more, search, back, play, the view toggles, colour swatches, the bar's + |
| **Icon and name** | Main places and actions a first-timer must find | The sidebar, Add a key, New deck, Pin to the phone's bar, Try this key |
| **Name alone** | Words are clearer than any icon | Save, Cancel, Keep it, Remove, Change |
| **Name and a line under it** | Settings and choices with a consequence | Every Settings row, first run's modules, Look tiles |
| **(i) beside the name** | A bigger setting that needs two lines more | Use OBS, Mic to watch, Effects, Text size |

Every icon-only control has a tooltip and the same words for screen readers; a tooltip may add the shortcut ("Close (Esc)"). On the phone, a long press on an icon-only tool says its name. The sidebar folded to icons shows each name on hover.

## Where actions live (plan 4.8)

| Place | For | Examples |
| --- | --- | --- |
| **On the page** | The one or two things the page is for | Add a sound, Save deck, Go live |
| **⋯ action menu** | Things you do to one item now and then | Rename, Icon, Move, Remove page, Remove deck, Remove a phone |
| **Small pop-up** | A quick pick that closes when chosen | A drop-down, an icon grid, the (i) bubble |
| **Pop-up (dialog)** | A question that must be answered before going on, or a short focused task | Go live?, Keep running?, Pair this phone?, First run |
| **Side panel** | Editing one thing while still seeing the page | A key, Add a phone, Help, Panic |
| **A bar on the page** | A warning before something that can't be undone | Remove deck, Remove page, Remove a sound, Remove picked keys, Forget all phones, Start over |

**Warn before what can't be undone.** The warning names the thing and what happens ("Remove Gameplay and all its keys? It goes when you save."), offers a safe way out first ("Keep it"), then the red button named for the action ("Remove page"). Something that Undo or Cancel brings back doesn't ask. Panic never asks: it has Undo.

## First run and first-time tips (plan 6.73)

Teach at the point of use, not with a tour up front: people skip a deck of welcome cards and forget it (Nielsen Norman Group on onboarding), while a short tip beside the thing itself sticks (Fluent 2's teaching pop-over, Material 3's guidance to keep onboarding brief and skippable). Choices live on the PC; the phone only pairs.

| Where | What | Rules |
| --- | --- | --- |
| PC, first start | First run, four steps in the pop-up frame: what it's for, pair your phone, a starting deck, try it | Three choices in sight per step; OBS and pairing can wait; × or Skip setup at any time |
| PC, each main page the first time | One tip at the bottom right: "New here", a title, one or two lines, Help for this page, Got it | One at a time; never in first run, while live, or over a pop-up or panel; Got it closes it for good; Settings › System › Show tips again |
| Phone, first start | One welcome screen: the mark, "Your phone, a control deck for your PC", three promises (home Wi-Fi and no account; nothing leaves your PC and phone; Panic and Mic Guard free), Step 1 of 2, Get started or See a sample deck first | Shown once; kept when pairing is reset |
| Phone, after pairing | Three tour cards over the deck: your keys, the bar, Panic | Skip always there; the keys work underneath |
| Phone, permissions | The camera only when Scan the QR code is tapped; notifications only once a stream link runs in the background | Asked at the moment they're needed, with the reason on screen first |

## Pop-ups and panels (plan 4.8)

The header (plan 4.33): the title (18 px, semibold) and the × on one line, centred on each other; the note under the title; the body's inset on the left, the × tucked in by its own padding on the right; a line under the header.

Every pop-up and panel has the same three parts: a **header** (its title, a line of help if needed, and a × that closes it), **content** that scrolls, and a **footer** under a line with buttons named for what they do. Menus (⋯), drop-down lists and the (i) bubbles are small pop-ups: no header or footer, they close when you pick or click away.

| Where | What | Frame |
| --- | --- | --- |
| PC | Go live?, Keep running?, Going live countdown, Pair this phone? | `Dialog` (400 wide for a question or a countdown, 460 for the rest) |
| PC | First run (four steps) | The `Dialog` frame: steps and title in the header with ×, Back, Skip setup and the next step in the footer |
| PC | A key, the library of actions, Add a key to the bar, Comes up by itself, Help, Panic, Add a phone | `SidePanel`, 420 wide: kind, title and × on top; Done (or Cancel and Save) at the bottom. A card inside is flat |
| Phone | Look, a slider key, and every other sheet | `BottomSheet`: handle, title and Close; content scrolls; `footer` for named buttons |
| Phone | Panic | `PanicSheet`: one big button and Undo |
| Both | ⋯ menus, drop-downs, (i) | Small pop-ups |

The phone's bar: the mic, pins and tools are squares; **Panic is two squares long** (owner, 12 Dec), on the phone and in the PC's pictures of it.

## Text boxes (plan 4.21)

One text box part per app (PC `TextField`, phone the rename box, website `.docs-search`). Every box has a name screen readers hear; a box people type into has a visible name above it, hint text under it, and its problem under it in words. Its edge always shows (3 to 1), turns the accent and thicker while typing, and fades when it can't be used. At least 44 px to tap.

Search boxes: a magnifier at the start; once something is typed, what matched before the end ("3 keys", "Nothing matches"; the website: "2 pages") and a round × to clear it. Esc clears first; a second Esc goes on to the page. Passwords and tokens have Show. A typed colour code is turned into the nearest colour allowed, and says so.

## Keyboard shortcuts (plan 4.22)

A shortcut is never typed into words ("Find a key (Ctrl+F)"). It is drawn as key caps, one per key (`KeyCaps`): at the end of an empty search box, after a tooltip's words, and in the top bar's Find anything. Screen readers hear it once, in the box's or button's name. Buttons take it with `shortcut: ["Ctrl", "S"]`.

## Settings with settings under them (plan 4.25)

A module's own switches hang from it as a tree: a thin line from under the module's icon, a short branch to each switch, the last one's line stopping at its branch. The lines are decoration; each switch's name says "OBS Studio, part of Streaming". A module that is off puts its switches away.

## Toolbars (plan 4.30)

Every page with a list uses one order. In the page header: the title (with ?) on the left; the search box and the main action (Add, Edit deck) on the right. Just above the list: tabs or groups on the left; filter, sort and the grid or list switch on the right, as icon buttons of one size, each with a tooltip; Edit or Select last. A chosen filter or sort shows as a chip that can be cleared. A size slider is short (about 160 px), never the page's width. The page's settings button is an icon with its words in the tooltip, and has a visible edge.

## Undo instead of asking (plan 4.32)

What can be undone happens at once: removing a key, several keys, a page or a deck in Edit deck goes straight away, and Undo (Ctrl+Z, up to 50 steps) puts it back; Cancel or not saving puts everything back too. A question comes first only for what can't be undone: Start over, deleting a backup, forgetting a phone. People stop clicking Yes without reading.

## Your own colour (plan 4.31)

Two ways to pick, like the colour pickers people know (owner's sample, 12 Dec): **Grid**, the first, nine hues across (red and green are kept for live and on, so it runs from teal through blue and purple to pink) and six shades down, each shade one white words read on as it is; and **Spectrum**, a strip of the hues with a fine slider under it. Under both: the colour's code to type or paste, and a preview of a main button and a link in it. When the guard darkens it, it says so plainly: "Made a little darker so white words on it stay readable".

## Parts

| Part | Rules |
| --- | --- |
| **Button** | Primary (the accent, one per view), chosen (white with a tick, one of a set), remove (a red outline; solid red only in the question that follows), plain (a surface), and a link button. At least 44 px tall to tap (36 px compact on the PC only). Words say what happens: "Save deck", never "OK" |
| **Field** | A label above, the box, a hint below; 40 px tall. The box is sunken with an edge that shows (3:1), turns to a 2 px accent ring on focus and red on an error, and can carry a fixed start (https://) or a unit. PC: `TextField` in `controls.slint` |
| **Drop-down** | A field with a chevron; its list on a raised panel, the row under the mouse lit, the chosen one ticked; Enter, Space or an arrow opens it. PC: `Select` |
| **Tick box** | 20 px, empty, ticked or part, with its words beside; Space ticks. PC: `Check` |
| **Switch** | For on/off settings: the track, the thumb and the word On or Off. PC: `Switch`; phone: `SwitchRow` (the whole row is the target) |
| **Segmented** | Two to five choices in a sunken strip, the picked one raised. PC: `Segmented` |
| **Stepper and tag** | A number between − and + with its unit; a short word on a plain chip with ×. PC: `Stepper`, `Tag` |
| **Tabs** | A row of chips; the chosen one is raised with an edge. In edit mode, ‹ and › move a tab |
| **Chip** | A short choice that changes at once (Tapped, Long pressed…). Chosen: white with a tick |
| **Card** | A group of related things: surface-1 with a soft fall, a hairline edge, medium corners, 16 px inside |
| **Key** | Medium corners, at least 96 px tall (56 px in Small and List). Its state is a word under the name, and a line on top when lit |
| **Side panel (PC)** | Opens from the right when you pick a key in Edit deck. A title, **Done**, and its own scrolling. The keys make room for it when they fit; on a small window it slides over them. Esc or Done closes it |
| **Sheet (phone)** | Rises from the bottom over a dimmed screen. A handle, a title, Close, its own scrolling. A tap on the dim part closes it |
| **Dialog** | One part on the PC, `Dialog` in `parts.slint` (plan 4.8): a header with the title, an optional line under it and ×; the content; a footer on a slightly darker band with the quiet answer, then the main one, each named for what it does ("Keep running", "Yes, pair it", never "OK"). Esc, × and a click on the dimmed area close it; a question that must be answered has no ×. On the phone the same job is the sheet. A small yes/no about one thing on the page (remove this key?) stays inline, beside the thing |
| **Tooltip and (i)** | PC (plan 4.9): Slint's own `Tooltip` holding our `TipBox` (a raised card, one or two plain lines, at most 280 px). Every button with a `description` shows it on hover; the ×, the window buttons, the fold button, the deck's arrows and the folded sidebar's icons show their names. `InfoButton` (i) sits beside the name of a bigger setting (16 of them: Use OBS, Panel inside OBS, Mic to watch, Effects…); screen readers hear the same words. Basic settings get none. Phone: a long press on an icon-only tool shows its name for a moment |
| **Toast** | One line about what just happened, at the bottom. Red only for a failure |

## Words

Labels name their thing (plan 4.24): a button, label or menu item makes sense read alone, the way a screen reader reads it (WCAG 2.4.6). "Phone settings", not "Its settings"; "Streamlabs token", not "Its token". "It" only in a longer sentence right after the thing is named.

One word for one thing (plan 4.27): **deck** (all the keys, with its pages), **key** (one square), **page** (one screen of keys), **bar** (the phone's strip with Mic, Undo and Panic), **Panic** (hides the stream at once), **Mic Guard** (warns when you talk while muted, or the mic is silent), **routine** (steps that run by themselves when something happens), **module** (a part of the app you can switch off). Page titles and buttons are short nouns or verbs; hints say why; errors say what happened and what to do next.

Order (plan 4.26): most used and most important first; safety (Panic, Mic Guard) always one step away; the order things happen in (connect, set up, use, after); related things together; the same order wherever a list repeats; anything that deletes last and apart; a footer's buttons with the quiet one first and the main one on the right. Settings › Your setup shows Profile first, then Modules.

From [brand.md](../brand.md):

- Plain words a 12-year-old understands. Say what happens, not how it works: "Phones get the deck when you save", not "Synchronises the configuration".
- Talk to the person ("your phone"), short sentences, no jargon, no exclamation marks.
- A button names its action; an error says what went wrong and what to do next.
- The product is a "control deck", its grid of keys a "deck". The name comes from `APP_NAME`, never typed.

## Accessibility

- Tap targets at least 44 px; keys much bigger.
- Never colour alone: every state has a word or an icon.
- Every control has a name for screen readers (`accessible-label` on the PC, `contentDescription` on the phone, `aria-label` on the website).
- Everything works from the keyboard on the PC and the website, with a visible focus ring.
- Reduce motion is honoured on all three.

## Adding a screen

1. Use the parts above; don't draw a new kind of button or card.
2. Use tokens only: no raw colour, corner or gap.
3. Check it in Midnight, Daylight and Neon Coast (`npm run pc-shots` takes those pictures).
4. Words: read them aloud. If a step needs explaining, the screen is wrong, not the words.

## Do and don't

| Do | Don't |
| --- | --- |
| Use a token or a role for every size, colour and corner | Type a number for padding, a gap, a corner or a font size |
| Give the same kind of box the same room | Make one card 16 inside and the next 24 |
| Shrink an inner corner by the padding around it | Put a 16 corner 4 inside a 16 box |
| Show every state: hover, pressed, focus, picked, off | Make a plain card lift on hover as if it were a button |
| Pair colour with a word or an icon | Let red alone say "live" or "muted" |
| Put a tooltip on every icon-only control | Leave an icon a first-timer can't name without a word |
| Name buttons for what they do: Remove page, Keep it | Write OK, Yes or Submit |
| Warn before what can't be undone, safe way first | Ask "Are you sure?" before something Undo brings back |
| Teach with one tip where it's used | Open with five welcome cards |
| Say only what was measured | Put a speed or a number on screen without a test behind it |
| Call it a control deck, works with OBS Studio | Use "OBS" or Elgato's "Stream Deck" in our name or icon |

