# The 12 Dec list in detail

The owner's requests of 12 December 2026, researched (full effort) so each can be built at medium effort without researching again. The order and the short list are in [plan.md](plan.md#the-12-dec-list); this page has the details. A build session reads [Rules for every item](#rules-for-every-item) and its own item's section, nothing else.

Each item says: **Today** (what the code does now, by file and name), **Research** (what the standards and similar apps do), **Build** (what we decided), **Ships** (each one fits one session), **Tests**, **Pictures**, **Docs** to update, **Owner checks** on the laptop or phone, and **Open points** (only real choices).

## What the research changed

In plain words, for the owner:

- **Live on the vertical stream alone isn't counted as live today.** The app only looks at OBS's own stream, so the On air chip, Mic Guard's silent-mic warning, marks, the recap, the live figures and "comes up while live" all stay off. The fix needs two meanings: "any stream is live" for those, and "this stream is live" for a scene key's On air mark, or a horizontal key would say On air while only the vertical stream is.
- **OBS can tell us every stream's figures**, vertical and multistream included: it lists every output it has, with bytes sent and frames dropped. One rule covers Aitum Vertical, Aitum Multistream and Aitum Stream Suite without code for each.
- **Meld Studio does have a way in after all** (9.6 said none): it answers on this laptop at port 13376. It has no password, so we only ever connect to this laptop.
- **PRISM Live Studio is built on OBS** and its code includes OBS's remote control, so it may work with no new code. One test on the laptop settles it.
- **XSplit, TikTok LIVE Studio and browser studios** have no public way in: shortcut keys only.
- **Pins on the phone's bar are copies on the PC** (change the key and the pin stays old), but links on the phone. They become links on the PC too.
- **Panic does its work in two parts**: hiding (scene, mics, sources) at once with Undo, then the other steps one by one without Undo. Its new list shows exactly that, in two groups, so it never claims an order it doesn't keep.
- **Saving in the side editor:** the key editor gets Cancel and Save at the bottom; Save saves the deck as "Save deck" does today. Panels whose settings save by themselves (Panic) keep one Done.
- **Dragging files from Windows Explorer** reaches the window without a position, so a dropped file goes to the page (Sounds adds sounds; a picked key takes the picture), never to the spot under the mouse.
- **Phone: hold a key to move it** clashes with keys that do something on a long press, and with your 11 December rule that arranging is a PC job. Left out unless you say otherwise.
- **No Mic Guard templates:** its Quiet voice to Loud voice slider with "Try it" already does that job.
- **Found on the way:** a new scene key keeps the name "Switch scene" until you type one; errors in a key's boxes show at the top of the Deck page, not under the box; the (i) help marks open only on hover, so a keyboard can't open them; decks can't be put in a new order at all.

## Rules for every item

- **One item per batch**, in the list's order. Commit locally; nothing is pushed until the owner says "push". Before calling an item done: `npm run check:changed`, the pictures retaken (`npm run pc-shots`; `npm run phone-shots` with Gradle 9.9.1 first in `PATH`), and the item's row in [plan.md](plan.md) set to Done with what was built.
- **Words and looks:** colours, sizes and radii from `Theme` (the tokens test forbids literal radii; font sizes come from `Theme.type-*`); a text in Heading's size and weight uses the `Heading` component; words follow the voice table in [brand.md](brand.md). Never write the product name in code.
- **Never colour alone** (WCAG 1.4.1): every state also has a word, an icon or a shape. Tap targets at least 44 px on the phone; buttons on the PC keep the `Button` sizes.
- **Every drag has a way without dragging** (WCAG 2.5.7): arrows, a menu item or "Move to…". Keyboard alone must reach every new control (WCAG 2.1.1), and a sticky header or footer must never hide the focused box (WCAG 2.4.11).
- **Never guess:** show a state only after OBS (or the app concerned) confirms it. **Say only what we measured:** no new number on a screen or the website without a measurement in `spikes/RESULTS.md`.
- **Privacy:** nothing new leaves the laptop and phone. Reading a program's file name is fine (Comes up by itself already does); reading what is on screen, or the keyboard, is not.
- **The phone never creates a key that runs a program, shortcut or website.**
- **Docs words test:** any line with "stream deck" in it must also name Elgato or Corsair.

## 6.63 Side editors: header, content, footer

**Today**

- `SidePanel` (pc/app/ui/app.slint): a header (title, note, ×), the settings, a footer with All settings and Done; Esc closes. Only Panic uses it (`panel == "panic"`).
- The key editor is a second, separate drawer inside `DeckScreen` (pc/app/ui/deck.slint, "The key panel", width `dock-width: min(420px, 42%)`): a small grey heading ("Edit key", "New key", "Change what it does") and one button that is both × and Done (`key-clicked(-1)`); a ScrollView with `Library` or `KeyEditor`; no footer.
- The deck is edited as a draft (`Editor` in pc/app/src/editor.rs, `changed()`, `check()`). Cancel and Save deck sit in the page's header, which the drawer covers at the owner's window size (see docs/design/pc/deck-edit.jpg: Save deck is hidden).

**Research**

- Fluent 2 Drawer: a header (title, close, quick actions like Back), a body, and an optional footer with the main buttons; header and footer stay put while the body scrolls.
- Material 3 side sheets: the actions sit at the bottom of the sheet.
- WCAG 2.4.11: a sticky footer must not cover the focused box.
- Our own dialogs (`Dialog` in parts.slint) put the quiet button left and the main button right; we keep that order in drawers too, so the app is consistent (Nielsen's heuristic 4), although Fluent puts the main button first.

**Build**

- Move `SidePanel` to pc/app/ui/parts.slint (deck.slint can't import from app.slint) and make it the one drawer for every side editor. The key editor's own copy goes.
- **Header** (stays put): an optional ← Back (for a step inside the panel, like "Change what it does"), a small grey line saying what kind of thing it is ("Key", "Panic", "Page"), the thing's name as the title (the key's name, updated as you type; "New key" before it has one), an optional ⋯ for the thing's other actions, and ×.
- **Content:** scrolls. Bottom padding the footer's height, so the last box can scroll clear of it. Check that Slint's ScrollView brings a focused box into view when Tab reaches it; if it doesn't, scroll it from the focused box's `y` in a `changed has-focus` handler.
- **Footer** (stays put), two kinds:
  - **Draft** (the key editor, and every deck setting: pages, Comes up by itself): Remove on the left where it fits (a quiet button with the danger colour and its word); Cancel and Save on the right, Save the main button. Save does what Save deck does (`Editor::check`, save, send to the phones; its description says so). Cancel puts this key back as it was when the drawer opened: `Editor` keeps a snapshot of the key (its place and a copy) taken in `select(Some(_))`, and a new `revert_key()` puts it back. A line above the buttons says "Not saved yet" while `changed()` is true.
  - **Saves by itself** (Panic and any settings that save at once, plan 6.4): All settings on the left, Done on the right. No Cancel: nothing is waiting to be saved.
- × and Esc close the drawer. In a draft drawer the changes stay in the deck's draft (nothing is lost; the page's Save deck and Cancel still show), exactly as Done does today. No "Are you sure?".
- **Built (12 Dec):** Cancel also closes the panel. Remove sits in the footer and asks there ("Remove this key?", Keep it or Remove), so the key editor's own Remove and question went. The picker's Close button went too: ← Back in the header returns to the key, × closes. Panic keeps its "Safety" line over the title.
- **Save keeps you in Edit deck.** Today's `save_deck` (pc/app/src/ui.rs) takes the `Editor`, which ends Edit deck and would close the drawer under you. The drawer's Save saves the same way (check, save, send to the phones), then starts a fresh `Editor` from the saved deck at the same page and closes the drawer, so the next key is one click away. The page's own Save deck still ends Edit deck.
- Ctrl+S in a draft drawer saves (the same as Save). Enter in a text box only finishes that box. Try `key-pressed` on the drawer's FocusScope first; if a text box swallows Ctrl+S, use `capture-key-pressed`.
- When the drawer opens, the focus goes to its first box (the key's name). Tab order: header, content, footer.
- One width for every drawer: `min(420px, 42%)`.

**Ships:** one: the shared drawer, the key editor in it, Panic's drawer in the "saves by itself" kind, Cancel with the snapshot, Ctrl+S.

**Tests**

- In pc/app/tests: `cancel_puts_the_key_back_as_it_was` (change the name, colour and a field, revert, compare) and `save_from_the_drawer_saves_the_whole_deck_and_stays_in_edit_deck`.
- The Slint checks pass (tokens, type scale, Heading).

**Pictures:** deck-edit, deck-steps, deck-library, deck-panic-panel, deck-panels.

**Docs:** site/src/docs/edit-deck.md (Save and Cancel are in the panel), try-the-app.md (a step: change a key, Cancel, change it again, Save), status.md, the plan row.

**Owner checks:** at the laptop's window size, Save is visible without moving the drawer; Esc, Ctrl+S and Tab do what this section says.

## 6.65 Better forms, and a stepper

**Today**

- `TextField` (pc/app/ui/controls.slint) has an `error` look, but no screen uses it. Labels are separate texts placed by each screen; there is no hint or error line under a box.
- A key's box errors come back from `Editor::set_field(name, value)` as text and go to `desk.problems` (`edit()` in pc/app/src/ui.rs), shown as a list on the Deck page, away from the box and often behind the drawer.
- First run already has steps: chips with ✓, "Step n of 4", and Back and Next (`FirstRun` in app.slint). The name `Stepper` is taken by the number box with − and + (controls.slint).
- Free text where a list would do: Comes up by itself takes programs as "zoom.exe, ms-teams.exe" and days as "Mon Tue Wed"; Panic's "Add a step" is a kind list plus a free "Scene or source" box.

**Research**

- WCAG 3.3.1 (say which box is wrong, in words), 3.3.2 (labels or instructions), 3.3.3 (say how to fix it), 1.4.1 (not colour alone).
- NN/g and Baymard: check a box when the person leaves it (on blur), never while they are still typing; clear the error as soon as it is fixed; still check everything on Save; put the message next to the box.
- Wizards (NN/g, Baymard): only for tasks done rarely or in a set order; name every step, show the step you're on and how many there are, never by colour alone, and the count must match the real steps.

**Build**

- **A `Field` part** (controls.slint): the label above (with "(optional)" when it is), the box (any control, as its child), then one line under it: the hint, or the error in its place (an ⚠ icon and the words, `Theme.live`). The box gets the error look while an error shows. Screen readers hear the hint or the error as the box's description.
- **Errors go under their box.**
  - Key fields: `FieldItem` (deck.slint) gains `error`; in ui.rs, a field edit that fails stores `(field name, words)` instead of adding to `desk.problems`. `set_field` already knows the field's name; no core change.
  - Other forms: each callback that can fail returns its words to that box's model.
  - A box is checked when you leave it (`changed has-focus` to false) or press Enter.
  - On Save, if anything is wrong: nothing is saved, the focus goes to the first box with an error, and the footer line says "2 things to fix".
- **Lists instead of typing:**
  - Days become 7 toggle chips (Mon to Sun).
  - Programs become `Tag`s: type a file name, Enter adds it, × removes it.
  - Times are checked as HH:MM, with the hint "Like 09:00".
  - Panic's free box goes with 6.62: the picker fills a real scene or source list.
- **Password and token boxes** get Show (they stay hidden by default): the OBS password, the Streamlabs token, the Home Assistant token.
- **Test** next to settings that can be tried: OBS (it exists as Look for OBS), vMix, Streamlabs, Home Assistant, the Elgato light, chat. Each test says what it found in words ("Found OBS 31.1, connected").
- **A `StepTrack` part** (parts.slint), taken out of first run's chips: names of the steps, the current one bold with "now" for screen readers, done ones with ✓, and the words "Step 2 of 4: Pair your phone". First run switches to it with no change in look.
- **Where steps go:**
  - First run (has them).
  - Add a key: Type, Action, Set it up (built with 6.70).
  - New deck: Pick a start, Name it, When it comes up (the last can be skipped).
  - Connecting OBS when it isn't found: Find OBS, Password, Test.
  - Connecting chat: Where you stream, Channel, Test.
  - Pairing on the Phones page, only if its flow has more than one screen; check first.
  - Everything else is a single screen and stays one.
- **The phone:** its few forms (pairing, a Plan part) get the same label, hint and error lines.

**Ships**

- A: `Field`, `StepTrack`, first run on `StepTrack`, the key editor's errors under their boxes.
- B: Settings forms (OBS, chat, Other apps, Profile): Show for passwords, Test buttons, day chips, program tags.
- C: steppers for New deck, OBS and chat; the phone's forms.

**Tests**

- In pc/app/tests: `a_bad_field_value_shows_under_its_box` (the error is tied to the field's name; `problems` stays empty), `save_with_a_problem_saves_nothing`.
- Kotlin: the phone's pairing code error text.

**Pictures:** first-run, deck-new, deck-edit, settings, settings-more, phones-pair.

**Docs:** site/src/docs/settings.md and getting-started.md where the screens changed; try-the-app.md (type a wrong time and see the line under the box); status.md.

**Open point:** none.

## 6.60 Drag and drop, with a landing box

**Today**

- **Deck keys** (`KeyGrid`, deck.slint): a drag starts after 8 px. The other keys slide aside (`shown()`). A box with a 2 px `Theme.link` border and an `accent-soft` fill marks the landing place. But the place is worked out from the held key's centre, so the held copy always sits on top of the box and hides it (docs/design/pc/deck-drag.jpg). The key editor's Earlier and Later move keys without dragging.
- **Sound pads** (`pad-grid`, sounds.slint): the same logic and the same hidden landing box, copied; ↑ ↓ in the list.
- **Routine steps** (routines.slint): the step fades to 0.4 and a thin line shows where it lands; ↑ ↓ too.
- **Page tabs** move with Move left and Move right in their ⋯. **Decks can't be reordered at all** (their ⋯ has Rename, Change icon, Remove deck). The two bar pins can't be swapped.
- **The phone has no drag.** A key's long press is one of its jobs (`long_press`), and keys like End stream are held to use.

**Research**

- Placeholders: show an empty placeholder where the item will land (Apple's guidelines, Zendesk Garden); a dashed outline when idle and a fill when an item is over it (Semrush).
- NN/g: show the drop zones as soon as the drag starts; never let a drop snap back without saying why.
- WCAG 2.5.7: every drag needs a single-pointer way without dragging (F108 fails a board whose cards only move by dragging).
- Slint 1.19.1 (our version) has:
  - `Path` with `stroke-dash-array`, which the software renderer draws;
  - `transform-scale-x/y` and `transform-rotation`, which our software renderer does not draw (in i-slint-renderer-software, `scale()` and `rotate()` are still to do and `supports_transformations()` is false), so nothing here may rely on them;
  - `DragArea`/`DropArea`, but only for drags inside the window.
- winit 0.30.13 on Windows tells us a file is over the window and when it is dropped, but not where (its `DragOver` ignores the point). So a file can only be dropped on the page, not on a spot.

**Build**

- **The landing box:** a `LandingBox` part (parts.slint): a rounded `Path` with a 2 px dashed line (`stroke-dash-array: [8px, 6px]`, `Theme.accent-hi`), 4 px bigger than a key on every side, over an `accent-soft` fill. It sits above the other keys and below the held one.
- **The held key** is lifted: 8 px bigger (4 px more on each side, its x and y moved back 4 px; the software renderer can't scale), a deeper shadow, and 85% opacity, so the dashed box shows through it and round its edge. It animates in over `Theme.quick` (none with Reduce motion).
- **One set of grid sums**, not three copies: a `GridMath` part with the columns, tile size and gap, and public pure functions `col-x`, `row-y`, `place-at` and `shown`. Keys, sound pads and routines use it.
- **Routine steps** get the landing box (a row's height) instead of the line; the rows slide like keys.
- **Sound pads** get the new landing box.
- **Keys onto a page tab or a folder:** while a key is held, the page tabs and folder keys show a dashed outline. Dropping on a tab moves the key to the end of that page; dropping on a folder puts it inside. A full page refuses the drop with a toast in words ("Gaming is full: a page holds 48 keys"); never a silent snap back. Without dragging: Move to… in the key's ⋯ (a list of pages and folders). New: `Editor::move_key_to_page(from, page)` and `move_key_into_folder(from, folder)`.
- **Tabs into a new order:** drag deck tabs and page tabs. Decks also get Move left and Move right in their ⋯ (the way without dragging); new `Editor::move_deck(at, by)`.
- **The two pins** on the bar swap by dragging, or with Swap in a pin's ⋯.
- **Steps on a key and in Panic** (cards from 6.70 and 6.62): the same landing box, with Move up and Move down in their ⋯.
- **Files from Windows Explorer:**
  - `window.window().on_winit_window_event(...)` in ui.rs listens for `HoveredFile`, `HoveredFileCancelled` and `DroppedFile`. Several files arrive as several events; collect them for 100 ms.
  - While files are over the window, a full-window overlay says what will happen, from the page and the files' types:
    - "Drop to add 3 sounds" (Sounds page; audio files);
    - "Drop to set Gameplay's picture" (Edit deck with a key picked; one image);
    - "Drop to bring in this deck" (a deck file, any page; opens the same import as Settings › Decks in files and backups);
    - "Can't use these files here" for anything else.
  - Sounds stay where they are on the disk: the app keeps the path (the Sounds rule).
- **The phone:** no dragging keys (see the open point).

**Ships**

- A: `LandingBox`, `GridMath`, the lifted key, keys, sound pads, routine steps.
- B: keys onto tabs and folders with Move to…, decks reorder with Move left and right, swapping pins.
- C: files from Explorer.

**Tests**

- In pc/app/tests: `a_key_dropped_on_a_tab_goes_to_the_end_of_that_page`, `a_full_page_refuses_a_key_and_says_why`, `move_deck_keeps_every_deck_and_its_pages`, `dropped_files_go_where_the_overlay_said` (the decision from page and file types, as a pure function).
- The shot props (`shot-drag-from`, `shot-drag-to`) also draw the lifted key and the landing box.

**Pictures:** deck-drag (retaken: the box must be visible), and new ones: sounds-drag, routines-drag, deck-drop-tab, file-drop.

**Docs:** site/src/docs/edit-deck.md and sounds.md; try-the-app.md (drag a key and see the dashed box; drop a sound file from Explorer onto Sounds); status.md.

**Owner checks:** dropping files from Explorer onto the window on Windows (the overlay appears and goes); dragging still feels smooth on the laptop.

**Open point:** the phone. Moving keys on the phone would mean either a separate order for that phone (like its own pins today), or sending the move to the PC. A long press is already a key's job, so it would need a Move keys mode in the Settings sheet. Recommended: leave it out, as arranging is a PC job (owner, 11 December).

## 6.66 A help button on every page

**Today**

- `InfoButton` (parts.slint) shows its words in a tooltip on hover only, so a keyboard or a touch screen can't open it.
- No page has a ? button, and F1 does nothing.
- The website has 22 guide pages (site/src/docs): after-the-stream, android-app, before-live, check-connection, coming-soon, connect-phone, decks, edit-deck, getting-started, index, live-chat, make-it-yours, mic-guard, obs-panel, panic-undo, privacy, routines, settings, share-decks, sounds, the-deck, vertical and work.

**Research**

- Nielsen's heuristic 10: help should be easy to search, about the task in hand, give concrete steps, and be short.
- Fluent 2's Info label: an (i) button next to a label opens a small popover on click or Enter. Esc closes it. Screen readers hear the label and then "more information". Don't hide anything needed to finish the task inside it, and put at most one link in it.
- Windows: F1 is help.

**Build**

- **`HelpButton`**: a ? icon button in each page's title row and in each drawer's header, before ×. Its description is "Help for this page (F1)".
- **The Help drawer** (6.63, the "saves by itself" kind) titled "Help: Deck", with:
  - what the page is for, in one line;
  - "How to", 3 numbered steps for its main task;
  - "Words on this page", 2 to 5 terms;
  - "More on the website", which opens that page's guide in the browser. It only opens a link; nothing is sent.
- **F1** opens Help for the page in front.
- **(i) marks** open on click or Enter (a popover under them, Esc closes, a click elsewhere closes), not only on hover. Each is 2 sentences at most, with at most one link, "More in Help", which opens the Help drawer at that topic.
- **Where the words live:**
  - The PC's in pc/app/src/help.rs: a list of topics, each with an id, page, title, line, 3 steps, words, and its guide page's file name.
  - The phone's in phone/shared, through `t()` with Hindi, like every phone word.
- **Topics:**
  - PC: Home, Deck, Edit deck, Sounds, Streaming, Routines, Phones, each Settings section, the key editor, Panic.
  - Phone: the Settings sheet, Sounds, Chat, Levels, Plan, Preview, Focus. The deck itself gets no ? (it's the live surface); its help is in the Settings sheet.
- **(i) marks** beside: Mic Guard's "How loud counts as talking", silent minutes, Ask first, Comes up by itself, the safe scene, Undo, and the sending speed.

**Ships**

- A: the PC's Help drawer, `HelpButton`, F1, and topics for the 7 pages.
- B: Settings sections, the drawers, and (i) marks that open on click.
- C: the phone, with Hindi.

**Tests**

- A repo test (tests/): every help topic names a guide page that exists in site/src/docs.
- In pc/app/tests: every page id has a topic.
- Kotlin: every phone help word has Hindi (the existing Hindi checks cover `t()`).

**Pictures:** a new help (the Help drawer over the Deck page); settings (with the ?); the phone's Settings sheet.

**Docs:** site/src/docs/index.md (the ? and F1); try-the-app.md; status.md.

## 6.64 "Comes up by itself" out of the way

**Today**

- In Edit deck, a card above the keys (deck.slint, "One line until opened") says "Comes up by itself", On or Off, and Set up opens it in place:
  - a tick for "When you go live";
  - a programs box with Set;
  - days, start and end boxes with Set.
- Its data: `Profile.apps`, `on_live` and `hours` (core deck.rs); the editor's `set_on_live`, `set_apps` and `set_hours`.
- The deck tab's ⋯ (Edit deck only): Rename, Change icon, Remove deck.

**Build**

- **The card goes;** the keys move up.
- **The deck tab's ⋯** gains "Comes up by itself…" between Change icon and Remove deck. It opens a draft drawer (6.63) with the deck's name as its title and three parts, each with a switch and a line:
  - **When you go live:** "The deck from before comes back after".
  - **When a program is in front:** program tags (6.65), and "Only the program's file name is read, never what's on screen".
  - **Working hours:** day chips, plus start and end times.
- **The deck's tab** shows a small "comes up by itself" icon after its name whenever any part is on, in view and in Edit deck. Its tooltip and screen-reader words say which parts are on ("Comes up while live and with zoom.exe").
- **Ctrl+K** finds it ("Comes up by itself: Meetings").

**Ships:** one.

**Tests**

- The editor's tests for `set_apps` and `set_hours` still pass.
- New: `the_deck_tab_says_when_it_comes_up` (words.rs).

**Pictures:** deck-edit (without the card), and a new deck-auto (the drawer).

**Docs:** site/src/docs/decks.md; try-the-app.md; status.md.

## 6.67 Live now in one slim line

**Today**

- The Deck page, when live and not editing, shows "Live now" and a row of four `StatTile`s (home.slint): On air with the clock, Dropped frames, Sending, Mic Guard.

**Research**

- OBS's own status bar shows these as one line at the bottom of its window.
- Detail belongs on Home's health card (6.56).
- WCAG 1.4.1: a warning needs a word, not only a colour.

**Build**

- **A `LiveLine`** under the page's title row, about 36 px: a red dot and "On air 0:09", then "0.0% dropped", "6,009 kb/s", "Mic Guard on", each with its icon, separated by "·".
- **Warnings:** a figure that needs a look uses the same rule as Home's tiles and turns amber with a word ("High", "Slow").
- **Clicking it** (or Enter) opens Home. It is one button for screen readers, which read the whole line.
- **On a narrow window:** On air and any figure that needs a look.
- **With several streams** (after 6.68): one time for each stream that is on, "Horizontal 0:09 · Vertical 0:03".

**Ships:** one, small; the per-stream times come with 6.68.

**Tests:** `the_live_line_says_each_figure_in_words` (words.rs), with a warning case.

**Pictures:** deck (live), deck-small.

**Docs:** site/src/docs/the-deck.md; status.md.

## 6.70 Picking what a key does; its steps as cards

**Today**

- **`Library`** (deck.slint): "What should this key do?", a search box and an "All groups" list side by side, a count ("180 actions"), then one flat list.
- **The groups** (`PACKS` in core actions.rs; `library()` and `step_library()` in editor.rs) are 15, of very different sizes:
  - editing 54, work 34, OBS 30, laptop 17, meetings 15, presenting 6;
  - vertical 5, steps 5, clocks 5, Streamlabs 4;
  - VoiceMeeter 3, Elgato light 3, gaming 2, vMix 1, Home Assistant 1.
  - 185 actions in all.
- **`KeyEditor`:**
  - "When it's" chips (Tapped, Long pressed, Tapped twice, On Shift);
  - step chips ("1. Switch scene", "2. Wait"), then Step earlier, Step later, Remove step;
  - then another row of Earlier, Later, Remove for the key itself;
  - Try this key, Make it a folder, Pin to the phone's bar.

**Research**

- Elgato's Stream Deck app (its Multi Action): actions are dragged into one top-to-bottom list, a Delay is its own step, a right-click on an empty key offers a menu, a double-click edits. Multi Actions can't be nested.
- Touch Portal: actions in categories with sub-categories, a click adds one, a step can be switched off without deleting it.
- Streamer.bot: a right-click adds a sub-action from a category menu, and Ctrl+Home and Ctrl+End move one to the top or bottom.
- Macro Deck: pick the plugin, then its action.
- Hick's law: fewer choices on screen at once are quicker to choose from.

**Build**

- **The picker in three steps** (`StepTrack` from 6.65):
  1. **Type:** tiles, 2 across in the drawer, each with an icon, its name and how many actions it has. Only modules that are on, and only groups with actions.
     - Small groups (vMix, Streamlabs Desktop, VoiceMeeter, Elgato light, Home Assistant) share one "Other apps" tile.
     - Steps (Wait and the like) shows only when adding a step.
  2. **Action:** the group's actions, each with its icon, name and its `hint` as one line; "← Types" goes back. Editing and Work show a sub-heading per app (`kind.app`): Premiere Pro, DaVinci Resolve, CapCut, Photoshop, Audacity…
  3. **Set it up:** the fields, as today.
- **Search** stays above step 1. Typing shows matches from every group at once (with the group's name on each), replacing the tiles; clearing the box brings the tiles back.
- **Recent:** the last 4 actions picked, above the tiles. Kept in the settings file, on this PC only.
- **Steps as cards:** one numbered list, each card with:
  - the number, the action's icon and name;
  - what it is set to ("Scene: Gameplay", "Wait 2 seconds");
  - a ⋯ with Move up, Move down, Copy and Remove.
  - A click opens the card's fields inside it, one card open at a time.
  - Drag a card to reorder it (6.60).
  - "+ Add a step" at the end opens the picker for a step.
- **The four jobs become tabs** over the list: Tapped, Long pressed, Tapped twice, On Shift. A tab with steps shows how many ("Tapped twice · 2"). Each job keeps its own list.
- **The key's own actions** move out of the body:
  - Remove key goes to the drawer's footer (6.63).
  - Make it a folder, Pin to the phone's bar, Move to… and Copy key go to the header's ⋯.
  - Earlier and Later become Move to… and the drag.
  - Try this key stays at the end of the content.
- **One summary function** `step_summary(&Action) -> String` in core gives the card's line. Panic's list (6.62) and the phone's "Step 2 of 4" use it too.

**Ships**

- A: the picker (Type, Action, Set it up; search; recent).
- B: step cards, job tabs, the header's ⋯.

**Tests**

- `the_types_list_only_modules_that_are_on` and `small_groups_share_other_apps` (editor.rs tests).
- `step_summary_says_what_each_step_is_set_to` (core).
- `copying_a_step_gives_it_its_own_fields`.

**Pictures:** deck-library (the types), a new deck-library-actions, deck-steps (cards), deck-edit.

**Docs:** site/src/docs/edit-deck.md; try-the-app.md (add a key through the three steps; make a key with two steps and reorder them); status.md.

## 6.62 Panic in the side editor

**Today**

- **`PanicSettings`** (settings.slint) is used in Settings › Panic and in the side panel. Its rows:
  - Safe scene (a list);
  - Mute the mic;
  - Mute desktop sound, when OBS has it;
  - the added steps, each with Remove;
  - an "Add a step" row (a kind list plus a free "Scene or source" box and Add);
  - Ask first on phones;
  - a line about Undo.
- **The steps** are a list of actions in the settings file (`panic` in core deck.rs, allowed when the action's `panic` flag is set).
- **The runner** (`Runner::panic` in core runner.rs) first runs every scene, mute, unmute, hide and show step at once, in one OBS batch with Undo. Then it runs the other steps one by one, without Undo. If OBS is closed it does nothing and says so.

**Build**

- **Opening it:** What Panic does and, in Edit deck, the Panic square on the bar open Panic in the drawer (6.63, the "saves by itself" kind). In view mode the bar's Panic square is a picture of the phone's bar; it never fires Panic (check what it does today and keep it inert).
- **The list in two groups**, matching what the runner does, so it never claims an order it doesn't keep:
  - **At once (Undo puts these back):**
    1. Cut to the safe scene (its scene list);
    2. Mute the mic (a switch);
    3. Mute desktop sound (a switch);
    4. then any hide, show and mute steps you added.
    - The safe scene and the mics are fixed rows that can be switched off but not removed.
  - **Then, one by one:** stopping the recording, a vertical scene, a sound, the desk sign… as step cards (6.70) with ⋯ Move up, Move down, Remove.
- **"+ Add a step"** opens the 6.70 picker showing only Panic's actions, with real lists for scenes and sources instead of the free box.
- **Under the list:** Ask first on phones (a switch and one line), and Undo in one true line: "Undo puts back the scene, mics and sources Panic changed at once".
- **Settings › Panic** shows the same part.

**Ships:** one, after 6.63 and 6.70. The vertical safe scene in the "at once" group comes with 6.68 (ship C).

**Tests**

- The runner's Panic tests stay as they are.
- New: `the_panic_list_groups_steps_the_way_they_run` (the model splits steps by the runner's rule; one list of ids shared by both, so they can't drift).

**Pictures:** deck-panic-panel, settings (Panic).

**Docs:** site/src/docs/panic-undo.md; try-the-app.md; status.md.

## 6.61 The phone's bar: keys straight onto it, per page or the same

**Today**

- **On the PC:**
  - `Profile.bar` (core deck.rs) holds up to 2 keys (`MAX_BAR_KEYS`).
  - `Editor::pin()` copies the picked key with new ids and drops its long press, two taps and Shift. Held keys and folders are refused.
  - The Deck page's bar section says "A pin is a copy: pin a key again after changing it".
- **On the phone:**
  - It already has its own pins by key id, which are links (`PageLayout.bar`, `barChoices`, `barKeys` and `toggleBarPin` in LookPages.kt, and "Use the PC's pins").
  - The deck message sends `bar` (hub.rs) and `showBar`.

**Research:** Material 3 navigation bars stay the same across pages; a bar that changes surprises people. So the default stays "the same on every page", and the per-page bar is a choice you make.

**Build**

- **Pins become links on the PC too.** An entry in the deck file's `bar` is either `{"key": "<key id>"}`, a link to a key on any page of this deck, or a whole key (old files, and keys made only for the bar).
  - The hub sends phones whole keys, with the linked key's id, so phones need no change and the key's state words match.
  - If the linked key is removed, its pin goes too, and the editor says so ("Gameplay was on the bar; it's off the bar too").
  - When the hub turns a link into a whole key, it drops long press, two taps and Shift, as `Editor::pin()` does today, and checks again that the key is not a folder or a held key: the linked key can change after it was pinned. A link that breaks these rules stays off the bar, with a problem in the editor.
  - The same key id can now be on a page and on the bar. Check that nothing assumes ids are unique across the two: the hub's lookups, `find`, and the phone's Compose `key`s.
  - The pin rules stay: 2 at most, no folders, no held keys.
- **"+ Add" on the bar:** when there's room, the bar section in Edit deck shows a dashed square with +. It opens a drawer listing this deck's keys by page, with a search; picking one links it. "A new key" at the end opens the 6.70 picker, for a key made only for the bar.
- **Same or per page:** a choice under the bar, "The bar's keys: Same on every page / Its own on each page".
  - Deck file: `barPer: "deck"` (the default) or `"page"` on the deck, and `bar` on a page, with the same entries.
  - A page without its own pins uses the deck's ("Uses the deck's pins").
  - The message gives each page its resolved `bar` when per page.
  - The phone uses `page.bar ?: deck.bar`; a phone's own pins (Look) still win, as now.
  - When the bar changes with the page, it fades (150 ms, none with Effects off), and screen readers hear "Bar: Clip, Mark".
- **Mic, Undo and Panic never change.**

**Ships**

- A: links and "+ Add" on the PC, with old copies still loading.
- B: per page: the deck file, the editor, the message, and the phone.

**Tests**

- tests/vectors/decks gains a deck with a linked pin and a per-page bar; Rust and Kotlin both read it.
- Rust: `old_pin_copies_still_load`, `a_pin_to_a_removed_key_goes_with_a_problem`, `the_hub_sends_linked_pins_as_whole_keys`, `a_page_without_pins_uses_the_decks`.
- Kotlin: `the_bar_follows_the_page`.

**Pictures:** deck-edit (the bar with +), the phone's deck, phone deck-side.

**Docs:** site/src/docs/the-deck.md and edit-deck.md; try-the-app.md (pin a key, rename it, see the bar follow; turn on "Its own on each page"); status.md.

## 6.59 Bulk edit

**Today**

- `Editor` holds one picked key (`select(Option<usize>)`).
- Nothing in the app can pick several things.
- `Toast` (parts.slint) has no button, so there's no Undo after a delete.
- Sounds, routines and phones are removed at once (`remove_sound` and `forget_phone` in engine.rs). In the deck editor a removal is part of the draft, so Cancel undoes it.

**Research**

- NN/g's three rules: offer Select all, show the actions in a bar that appears for the selection, and confirm with Undo.
- Windows' selection modes: Ctrl+click adds one; Shift+click picks a range.
- eBay's bar appears once one item is picked.
- Put the bar near the items, and say plainly when some items couldn't change.

**Build**

- **Starting:** a Select button in the page header, or Ctrl+click and Shift+click on items. Ctrl+A picks all, and Esc stops.
- **Picked items:** in select mode each item shows a round tick box in its corner; a picked one is ticked and gets a 2 px accent outline (shape and colour).
- **A bar at the bottom of the page** (sticky): "3 picked", the actions for that page, Select all, Done.
- **What each page can do with them:**
  - **Deck keys** (Edit deck): Move to page…, Move to folder…, Colour…, Copy to deck…, Remove. All part of the draft, so Cancel undoes.
  - **Sounds:** Group…, Volume…, Remove, with an Undo toast.
  - **Routines:** Turn on, Turn off, Remove, with an Undo toast.
  - **Phones:** Forget. This asks first, because a forgotten phone must pair again; no Undo is possible.
  - **Decks:** a Manage decks list (from the deck tabs' area), with Remove and Export.
- **Toast** gains one action button ("Undo", for 8 seconds).
- **Results in words:** "Moved 3 keys to Gaming", or "Moved 2 of 3: Gaming is full (a page holds 48 keys)".

**Ships**

- A: the selection model, the bar, and Deck keys.
- B: Sounds, Routines and Phones, with the Undo toast.
- C: Manage decks.

**Tests**

- `moving_several_keys_keeps_their_order`, `a_full_page_takes_what_fits_and_says_so` (editor).
- `removing_sounds_can_be_undone` (engine).
- `forgetting_phones_asks_first`.

**Pictures:** a new deck-select (three keys picked, the bar), sounds-select, routines-select.

**Docs:** site/src/docs/edit-deck.md, sounds.md and routines.md; try-the-app.md; status.md.

## 6.68 Live means any stream

**Today**

- **"Live" is only OBS's own stream.** `LiveState::live()` is `stream == "live"` (core live.rs), and `Hub::streaming()` is the same. The state the PC and the phone get has `live` (OBS's stream) and `vertical.live` (Aitum Vertical, from its events).
- **These look only at OBS's own stream:**
  - the stats loop (engine.rs, `GetStreamStatus` every 2 s);
  - the On air chip and Home (words.rs);
  - Mic Guard's silent-mic warning (live.rs);
  - the recap (it starts from OBS's `live_since`, hub.rs);
  - marks ("Not live: a mark needs a stream");
  - `number.clips`;
  - decks that come up while live (`autoswitch.live_changed`);
  - routines' go-live and stream-ends;
  - tray alerts and Ctrl+K;
  - the phone's `state["live"]` (DeckScreen.kt).
- **Only these already follow the vertical stream:** vertical scene keys (6.33) and the recap's vertical scene list (6.23).
- **Panic** cuts only OBS's own scene; a vertical scene step runs after the hiding, with no Undo.

**Research** (read from the sources)

- **obs-websocket** `GetOutputList` lists every output OBS has (`obs_enum_outputs`), plugins' outputs included. Each has `outputName`, `outputKind`, `outputActive`, and `outputFlags`, which includes `OBS_OUTPUT_SERVICE`.
  - `GetOutputStatus` gives an output's `outputActive`, `outputReconnecting`, `outputDuration`, `outputBytes`, `outputSkippedFrames` and `outputTotalFrames`.
  - **Every streaming kind** (`rtmp_output`, `ffmpeg_mpegts_muxer`, `whip_output`) has the SERVICE flag; recording and replay outputs don't. So the rule "a stream is an active output with the SERVICE flag" finds every stream.
  - **OBS's own stream** is the output `simple_stream` (Simple mode) or `adv_stream` (Advanced).
- **Aitum Vertical** (vendor `aitum-vertical-canvas`):
  - Requests: `version`, `switch_scene`, `current_scene`, `get_scenes`, `status` (streaming, recording, backtrack, virtual_camera: no figures), start, stop and toggle for streaming, recording and backtrack, `save_backtrack`, `add_chapter`.
  - Events: `streaming_started`, `streaming_stopped`, and the same for recording, backtrack and virtual camera (we already listen).
  - Its stream outputs are `vertical_canvas_stream`, or `vertical_canvas_stream_<name>` when it streams to several places. They are normal outputs, so `GetOutputStatus` gives their figures.
- **Aitum Multistream** (vendor `aitum-multistream`): `get_outputs` (name, and whether it is vertical), `start_output`, `stop_output`; events `output_started` and `output_stopped`. Its outputs are `aitum_multi_output_<name>`.
- **Aitum Stream Suite** (vendor `aitum-stream-suite`, OBS 31.1 or newer, real OBS canvases):
  - `get_canvas` (name, uuid, size), `switch_scene` and `get_scenes` for a canvas;
  - `get_outputs`, `start_output`, `stop_output`, `start_all_streams` and `stop_all_streams`;
  - events `canvas_changed` and `outputs_changed`.
  - Aitum points people to it on OBS 32, where some users report Aitum Vertical's remote control stopped working.
- **obs-websocket 5.7** adds `GetCanvasList` and canvas events for OBS 31.1's extra canvases; switching scenes on another canvas isn't there yet.

**Build**

- **Two meanings in the state** (named here so the PC and the phone agree):
  - **`liveAny` (true when any stream is on)** is used for: the On air chip and its timer (from the first stream that started), Mic Guard's silent mic, the recap, marks, `number.clips`, the stats loop, decks that come up while live, tray alerts, Ctrl+K, and the phone's on-air uses (go through each `state["live"]` in DeckScreen.kt).
  - **Each stream's own live** is used for: a scene key's On air mark. A horizontal key says On air only while OBS's own stream is on; a vertical key, only while the vertical stream is on (as now).
  - `live` keeps its meaning (OBS's own stream), so older phones keep working.
  - A new `streams` list: `[{id, name, canvas: "main" or "vertical", live, since, reconnecting}]`.
- **Names:**
  - `simple_stream` and `adv_stream`: "Horizontal".
  - `vertical_canvas_stream`: "Vertical"; with `_<name>`: "Vertical: <name>".
  - Aitum Multistream's outputs: their names from `get_outputs`.
  - Anything else with the SERVICE flag: its output name as OBS gives it.
- **Routines:** "When I go live" runs when the first stream starts; "When the stream ends" when the last one ends.
- **Recap:**
  - It starts when the first stream starts and ends when the last one ends.
  - It gains each stream's start and end.
  - Its horizontal and vertical chapter lists stay as they are.
  - A mark while only the vertical stream is live goes to the recap with the vertical stream's time.
- **Figures for each stream:**
  - While `liveAny`, the stats loop sends one `RequestBatch` every 2 s: `GetStats`, `GetOutputStatus` for each active stream, and `GetOutputList` every 10 s (the names kept in between). One batch, not several round trips, for the 2% CPU rule.
  - Each stream's speed comes from the change in its bytes, and its dropped share from its frames.
  - Home's health card gets a switch (Horizontal / Vertical / each extra stream), and the live line (6.67) shows each stream's time.
  - Only streams OBS lists are shown; nothing is guessed.
- **Panic hides every live stream:**
  - A new setting, the vertical safe scene, picked from the vertical scenes, in Settings › Panic and the Panic drawer. It shows when the vertical canvas exists.
  - No extra round trip before hiding (the 300 ms rule): the old vertical scene for Undo is the tracked `Vertical.scene` (core live.rs), or, when that is empty, a `current_scene` vendor request first in the same serial batch, the way `hide()` gets the horizontal scene with `GetCurrentProgramScene`. The vertical `switch_scene` goes in that batch too (a vendor request can go in a batch). Undo switches it back.
  - Measure Panic with both canvases on the laptop against the 300 ms target.
- **Several streams:** counted as live and shown with their figures. Starting and stopping one is a later key, only through what OBS confirms.
- **Stream Suite:** read its canvases (`get_canvas`) and treat its vertical canvas like Aitum Vertical's (scenes, switch, live from its outputs).
- **The pre-stream check** already runs before `vertical.stream.start`. Make sure every start (any stream) gets it.
- **The stand-in OBS (FakeObs) learns first:** `GetOutputList`, `GetOutputStatus`, and the three Aitum vendors' requests and events.

**Ships**

- A: `liveAny`, `streams`, the recap, Mic Guard, coming up while live, routines, marks, and the phone.
- B: figures for each stream (Home's switch, the live line).
- C: Panic's vertical safe scene and Undo.
- D: Stream Suite and Multistream.

**Tests** (in pc/core and pc/app; the stand-in OBS first)

- `only_the_vertical_stream_live_counts_as_live` (the chip, recap, mark, Mic Guard's silent mic, coming up while live)
- `a_horizontal_scene_key_is_not_on_air_while_only_vertical_is_live`
- `every_stream_is_found_from_obs_outputs`
- `figures_come_for_each_stream`
- `panic_cuts_both_canvases_and_undo_puts_both_back`
- `the_last_stream_ending_ends_the_recap`
- Kotlin: the phone's chip with only the vertical stream live.

**Pictures:** home-live (with the switch), deck (live line with two times), the phone's deck while vertical-only live.

**Docs:** site/src/docs/vertical.md, panic-undo.md and after-the-stream.md; try-the-app.md (go live on the vertical stream only and check each part); status.md; `spikes/RESULTS.md` (Panic's time with two canvases).

**Owner checks:** going live on the vertical stream only, with OBS's own stream off; Panic with both; the time Panic takes.

**Open point:** which plugin and OBS version the owner streams vertical with: Aitum Vertical or Aitum Stream Suite, and OBS 31 or 32. Aitum Vertical's remote control is reported broken on OBS 32 for some users, and Stream Suite has its own name the app doesn't speak yet (ship D).

## 6.69 More streaming apps

**Today:**

- **What the app talks to:** `pc/apps` talks to vMix (web API), Streamlabs Desktop (its remote control and token), the Elgato light and Home Assistant, each with a stand-in for tests. They are set up in Settings › Other apps.
- **Panic only works through OBS;** with OBS closed it hides nothing.
- **Mic Guard** already hears the mic through Windows while OBS is closed.

**Research** (what each app offers on this laptop, never through an online account)

| App | Way in | What it can do | Plan |
| --- | --- | --- | --- |
| Meld Studio | A WebSocket on this laptop, port 13376, speaking Qt WebChannel; no password. Meld's own Elgato plugin and Streamer.bot use it | Scenes, layers, mute, record, stream (from community notes) | Connect, and keep the first answer: WebChannel's `init` lists every object, method and signal, so we work from what Meld says, not from guesses. Then: scene, stream, record and mute keys; Panic and live through it |
| PRISM Live Studio | Built on NAVER's copy of OBS, whose code includes obs-websocket | Everything OBS does, if it is switched on | Owner check: open PRISM, look for WebSocket server settings in Tools, and try our app on port 4455. If it works, it is "works with PRISM" with no new code |
| XSplit Broadcaster | Only through an XSplit extension for Elgato's plugin (public beta); not documented | — | Shortcut keys only |
| Wirecast | Windows automation (COM), and global hotkeys | Shots, broadcast, record | Later, only if the owner uses it: COM is Windows-only code behind an interface with a stand-in |
| TikTok LIVE Studio | No public way in found; only a third-party plugin | — | Shortcut keys only |
| StreamYard, Restream Studio | In the browser | — | Say so on the website |
| Streamlabs Desktop, vMix | Done in 9.6 | Keys | The owner tries them |

**Build**

- **One shape for every streaming app,** a `StreamApp` part in `pc/apps`: whether it is live, its scenes, switching scene, muting the mic, and its figures. Each answer can be "not reported by this app".
- **Live from any connected app counts as live** (6.68's `liveAny`).
- **Panic:** when OBS is closed but another connected app is live, Panic hides through it: its own safe scene, set in Settings › Other streaming apps, and muting its mic where it can. What it couldn't do is said in words.
- **Mic Guard:** the mic level from Windows (works now). Talking while muted needs the app's mute state; where the app doesn't report it, Windows' mute is used.
- **Settings › Other streaming apps:** a table of each app: Connected, Not found or Not tried, and ✓ or — for Scenes, Live, Panic and Figures.
- **The website's "Works with" table** says the same, nothing more.

**Ships**

- A: `StreamApp`, with vMix and Streamlabs counting as live and Panic through them.
- B: Meld: connect and keep its answer. Waits on the owner installing Meld (free).
- C: PRISM check (owner).
- D: the website table.

**Tests**

- `panic_goes_through_another_app_when_obs_is_closed`, `an_app_that_cannot_say_is_never_guessed` (with the stand-ins).
- Meld's stand-in answers WebChannel's `init` from a recorded answer once we have one.

**Docs:** site/src/docs/work.md or a new works-with page; docs/feature-map.md; decisions.md (Meld has a way in after all; recorded on 12 December 2026); status.md.

**Owner checks:** PRISM on port 4455; Meld's answer saved to a file and sent.

## 6.71 Fewer steps, and templates for everything

**Today**

- **19 deck templates** in five groups (pc/app/src/gallery.rs), and first run's starting decks (pc/app/src/templates.rs). Templates fill keys from what OBS has: its scenes and mic (`Found`).
- **No templates** for routines, Panic, the show plan or sound pads.
- **A new scene key is still called "Switch scene"** after you pick its scene: `add_key` names it after the action, and only vertical scene keys get renamed ("V: Gameplay").
- **No copy and paste of keys,** and no "add every scene".
- **Mic Guard** already has a Quiet voice to Loud voice slider with Try it.

**Research**

- Elgato's Stream Deck app: right-click an empty key for a menu; double-click a key to edit it; profiles to download.
- NN/g: ready-made starts and filled-in defaults cut the work, and every step that can be removed should be.
- Count steps the simple way (a click, a key press, a choice) before and after.

**Build**

- **First, the walk:** count the clicks for 10 tasks from the code and the pictures, and put the counts in a table here before building:
  1. add a scene key;
  2. add every scene;
  3. make a key with two steps;
  4. pin a key;
  5. set Panic's safe scene;
  6. add a sound;
  7. a routine "when I go live";
  8. a show plan;
  9. change a key's colour;
  10. move a key to another page.

  Drop anything below that already exists.
- **Keys named from what they do:** while a key's name is still the action's own, picking its scene, source, sound or program names the key after it (the vertical rule, for every key).
- **Make keys from OBS:** in Edit deck (on an empty page, and in the page's ⋯), a button reads OBS's scenes and mic (`Found`) and lists one key per scene not on a key yet, plus Mark and Clip if missing. Each row has a tick, all ticked, and Add adds them.
- **Suggest Panic's safe scene:** a scene whose name has "brb", "right back", "starting", "break", "pause" or "away" is suggested (you confirm). It is never set by itself.
- **Copy and paste keys:** Ctrl+C and Ctrl+V on the deck in Edit deck, and Copy in a key's ⋯. A pasted key gets new ids, and it can go to another page or deck.
- **Rename in place:** a double-click on a key in Edit deck edits its name right on it. Enter keeps it; Esc puts it back.
- **Right-click an empty spot** (or the Add a key tile): the 5 most likely keys for this deck's kind, then More… (the picker).
- **Undo instead of "Are you sure?"** for removing keys (the draft), sounds and routines (6.59's Undo toast).
- **Templates,** one tap, then editable; only actions that exist today:
  - **Routines:**
    - "When I go live: start recording" (go live → `record.start`).
    - "When the stream ends: stop recording" (stream ends → `record.stop`).
    - "When the stream ends: mute every mic" (`mic.all.mute`).
  - **Panic:**
    - Hide everything (safe scene, mic, desktop sound).
    - Just mute (mic and desktop sound).
    - Cut to BRB (the scene only).
  - **Show plan** (parts with minutes, each with a scene when OBS has one by that name):
    - Just chatting: Intro 5, Chat 40, Outro 5.
    - Gaming night: Starting soon 5, Game 90, Break 10, Game 60, Outro 5.
    - Podcast: Intro 3, Topic one 20, Topic two 20, Questions 15, Outro 2.
  - **Sound pads:** named empty pads (Intro, Outro, Win, Fail, Drumroll), each asking for your own file. No sounds come with the app.
  - **Keys with several steps:**
    - Be right back (BRB scene, every mic muted).
    - Back on (your main scene, every mic on).
    - Clip and mark (`replay.save`, then `chapter.add`).
  - **None for Mic Guard** (its slider does it) or the bar (6.61's + does it).
- **First run's last step** ("Next, if you like") offers the templates that fit the modules picked.

**Ships**

- A: the walk and its counts; keys named from what they do; copy and paste; rename in place.
- B: Make keys from OBS; the safe-scene suggestion; right-click.
- C: templates for routines, Panic, the show plan, sound pads and keys.
- D: the counts again, after.

**Tests**

- `a_scene_key_takes_its_scenes_name`, `a_name_you_typed_stays` (editor).
- `pasted_keys_get_new_ids`.
- `keys_from_obs_skip_scenes_already_on_keys`.
- `the_safe_scene_is_only_suggested`.
- `every_template_passes_the_deck_checks` (each template's actions exist, its fields are valid, it loads).

**Pictures:** deck-new (templates), a new deck-from-obs, routines (templates), deck-edit.

**Docs:** site/src/docs/getting-started.md, edit-deck.md, routines.md and sounds.md; try-the-app.md; status.md; this page's counts table.

## Sources

**Standards and design systems**

- [WCAG 2.2: 2.5.7 Dragging Movements](https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements), and its failure [F108](https://www.w3.org/WAI/WCAG22/Techniques/failures/F108.html)
- [Fluent 2: Drawer](https://fluent2.microsoft.design/components/web/react/core/drawer/usage) and [Info label](https://fluent2.microsoft.design/components/web/react/infolabel/usage)
- [Material 3: side sheets](https://material.io/components/sheets-side)
- [Windows: selection modes](https://learn.microsoft.com/windows/apps/design/controls/selection-modes)
- [PatternFly: bulk selection](https://www.patternfly.org/patterns/bulk-selection/)
- [Zendesk Garden: drag and drop](https://garden.zendesk.com/patterns/drag-and-drop)
- [Apple: drag and drop](https://developer-rno.apple.com/design/human-interface-guidelines/patterns/drag-and-drop)

**Research on how people use screens**

- [NN/g: drag and drop](https://www.nngroup.com/articles/drag-drop/)
- [NN/g: wizards](https://www.nngroup.com/articles/wizards/)
- [NN/g: hostile error messages](https://www.nngroup.com/articles/hostile-error-messages/)
- [NN/g: errors in forms](https://www.nngroup.com/articles/errors-forms-design-guidelines/)
- [NN/g: bulk actions](https://www.nngroup.com/videos/bulk-actions-design-guidelines/)
- [Baymard: inline validation](https://baymard.com/blog/inline-form-validation)
- [Baymard: progress indicators](https://baymard.com/blog/progress-indicator-ui-ux)

**Similar apps**

- [Elgato: Multi Actions](https://www.elgato.com/us/en/explorer/products/stream-deck/how-to-use-multi-actions/)
- [Touch Portal: the button editor](https://www.touch-portal.com/blog/post/tutorials/button-edit-window-explanation.php)
- [Streamer.bot: actions](https://docs.streamer.bot/guide/actions)

**OBS and its plugins**

- [obs-websocket source](https://github.com/obsproject/obs-websocket) (`RequestHandler_Outputs.cpp`, `Obs_ArrayHelper.cpp`)
- [OBS Studio source](https://github.com/obsproject/obs-studio) (`rtmp-stream.c`, `obs-ffmpeg-mux.c`, `whip-output.cpp`, `SimpleOutput.cpp`, `AdvancedOutput.cpp`)
- [Aitum Vertical](https://github.com/Aitum/obs-vertical-canvas), [Aitum Multistream](https://github.com/Aitum/obs-aitum-multistream) and [Aitum Stream Suite](https://github.com/Aitum/obs-aitum-stream-suite) (their sources)
- [OBS forum: the canvas API over obs-websocket](https://obsproject.com/forum/threads/plugin-development-canvas-api-over-obs-websocket-vendor-requests-and-iso-recording-plans.196332/)
- [OBS forum: Aitum Vertical](https://obsproject.com/forum/threads/aitum-vertical.166504/latest)

**Other streaming apps**

- [PRISM Live Studio source](https://github.com/naver/prism-live-studio) and [NAVER's copy of OBS](https://github.com/naver/obs-studio)
- Meld Studio:
  - [Meld Bridge notes](https://mint-shock-digital-garden.vercel.app/Meld-Bridge)
  - [Streamer.bot: Meld Studio](https://docs.streamer.bot/api/csharp/methods/meld/meld-studio-connect)
  - [Meld's integrations](https://meldstudio.co/blog/docs/integrations)
- XSplit Broadcaster:
  - [XSplit's controller plugin on Elgato's marketplace](https://marketplace.elgato.com/product/xsplit-controller-44cf01af-8066-43f0-983f-b141a18772a7)
  - [XSplit: Elgato Stream Deck tutorial](https://support.xsplit.com/en/article/elgato-stream-deck-quick-tutorial-1i9jeb9)
- [TikTok LIVE Studio plugin on Elgato's marketplace](https://marketplace.elgato.com/product/tiktok-live-studio-ba05f173-6d92-4b6e-9f23-fbf0d61ee79e)

**The libraries we use** (read in the cargo registry, versions as pinned)

- Slint 1.19.1 (`builtin_elements.rs`: `DragArea`, `DropArea`, `stroke-dash-array`, `transform-scale`); i-slint-renderer-software 1.19.1 (`lib.rs`: `scale()` and `rotate()` not done, `supports_transformations()` false)
- winit 0.30.13 (`platform_impl/windows/drop_handler.rs`)
