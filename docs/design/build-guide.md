# Build guide: from the final designs to code

The final designs of 27 November 2026 live in the design canvas (a claude.ai artifact: https://claude.ai/artifact/8XmHUcAbs4sEJhwgt5X4C7). This page carries everything code needs from it, so no session has to open the canvas. If this page and the canvas disagree, this page wins; fix the canvas afterwards.

Who it's for: whoever writes the code, person or Claude. Every number here is a target to measure, not a claim. Rules that never bend are in [CLAUDE.md](../../CLAUDE.md); colours and words in [brand.md](../brand.md); messages in [architecture.md](../architecture.md); the work list in [modules.md](../modules.md).

## 1. Rules before any code

| Rule | What it means on a screen |
| --- | --- |
| Never guess | A state shows only after OBS or Windows confirms it. A key can look pressed; its words wait for the answer. |
| Never in the stream's path | We only send commands. If the app stops, the stream carries on, and every screen says so. |
| Private by default | Sound, video, chat, keys and files stay on the PC and phones. Scene pictures travel only on your own Wi-Fi, only while Preview is open. |
| Chrome 95, no framework | Plain HTML, CSS and JavaScript on the phone. No build step. Anything newer needs a fallback. |
| Cheap to draw | Gradients and shadows never move. Only `transform` and `opacity` animate. Light effects for old phones. |
| Words, not colour | Every state has a word. Colour, outline and position only help. |
| Panic is always one tap away | Every phone screen keeps the bar, or a Panic button where the bar is hidden. |

## 2. Where each part lives

This table names the first app's files, kept as the design record; today's files are in [code-structure.md](../code-structure.md).

| File | What it holds |
| --- | --- |
| `project_control/ui/phone/design.css` | Tokens, themes and shared parts for the phone page, the PC window and the website. The one source of colour. |
| `project_control/ui/phone/index.html`, `app.css`, `app.js` | The phone page: frame, pages, keys, bar, sheets. `app.css` holds layout; colours come from tokens. |
| `project_control/ui/phone/icons.js` | The one icon set, 24 px grid, outline. New icons (layouts, apps, desk sign) go here. |
| `project_control/ui/phone/lang.js` | The phone's words in other languages. Key, scene and sound names and chat are never translated. |
| `project_control/ui/phone/sign.js` | Signs and numbers every message from the phone. Never bypassed. |
| `project_control/ui/phone/keys.js` | How a key shows a tap while the PC answers (section 5). The page draws; this file decides when. Tested to the millisecond in Node. |
| `project_control/ui/desktop/` | The PC window: Home, Deck, key editor, Sounds, Phones, Settings, first run. |
| `project_control/web/dock.py`, `ui/phone/dock.js` | The panel inside OBS. |
| `website/src/`, `website/build.py` | The download site. The build copies `design.css`. |
| `android/` | The WebView shell. The bridge adds only what a page can't do: buzz, screen on, tiles, widget. |

## 3. Colours: Midnight

Midnight replaces the grey-and-blue look. What each colour means stays the same, apart from one change made in the version 2 designs: **red now means live, on air and muted; green means on**. Since 17 December 2026 (flow review 33) a solid red fill is for live and Panic alone, problems and errors are amber with the alert mark, and Delete is a plain button with red words and a red edge. Themes change only semantic tokens. Keep every token name that exists today, change the values, then add the new names.

| Token | Today | Midnight | Used for |
| --- | --- | --- | --- |
| `--bg` | #0E0E0F | #0A0912 | Behind everything |
| `--surface-1` | #1C1C1E | #15131F | Cards, sidebars |
| `--surface-2` | #242427 | #1D1A2A | Keys, raised tiles |
| `--surface-3` | #2E2E32 | #28243A | Pressed, hover, selected |
| `--sunken` | new | #0E0C17 | Fields, tracks, segmented backgrounds |
| `--line` | white 8% | #262233 | Card edges |
| `--line-2` | new | #332F45 | Key edges |
| `--line-strong` | #636366 | #6B6681 | Busy key edge, fields, edges that must stay visible (3 to 1 or more on every card, 0.64.0; first #635E7A, which fell to 2.98 on cards) |
| `--text` | #F2F2F7 | #F0EEF8 | Main text |
| `--text-2` | #A1A1A6 | #ACA7C0 | Secondary text |
| `--text-3` | #8E8E93 | #918BA8 | Hints, 12 px at least |
| `--accent` | #0B63CE | #6B4EF6 | The one main action, switches that are on |
| `--accent-hi`, `--accent-lo` | #1A73E0, new | #7458FF, #5B3FE8 | Top and bottom of the main button |
| `--accent-soft`, `--accent-line` | blue 14%, new | #1E1838, #3E3180 | Selected fill and edge |
| `--link`, `--focus` | #409CFF | #B3A4FF | Links, Back, the focus ring, "Next" |
| `--live` | new | #E5484D | Live, on air, muted |
| `--live-text`, `--live-soft`, `--live-line` | new | #FF9B96, #2D111C, #64233A | Red words, fills, edges |
| `--danger` | #FF453A | #E5484D | Same as `--live` |
| `--danger-fill`, `--panic` | #D70015 | #C42A33 to #A51F27 | Panic and End stream only |
| `--ok` | #30D158 | #33C08A | On, ready, saved (not live) |
| `--ok-text`, `--ok-soft`, `--ok-line` | new | #74E3B2, #0E2A20, #1D5840 | Green words, fills, edges |
| `--warn` | #FFD60A | #F5B83D | Check this |
| `--warn-text`, `--warn-soft` | new | #FFD27A, #2C2210 | Amber words, fills |
| `--safety`, `--safety-soft` | new | #D2C6FF, #221A3D | Notes about the free-forever safety net |
| `--key-top`, `--key-bottom` | new | #252136, #1B1828 | A key's soft gradient |
| `--glow-top` | new | #1A1530 | The violet glow at the top of each screen |
| `--brand` | new | 135deg, #7458FF, #B44FF0, #FF6FA8 | Brand moments only, never a state, never under white words |
| `--brand-strong` | new | 135deg, #6B4EF6, #9B3FE6, #C93A78 | Big buttons with white words (website, the countdown) |

Contrast, measured with the WCAG formula: white on `--accent` 5.2 to 1; `--link` on `--bg` 9.1 to 1; `--text-3` on `--surface-3` 4.6 to 1; `--text` on `--bg` 17.2 to 1. Every stop of `--brand-strong` passes 4.5 to 1 under white words; `--brand` does not, so it never carries words.

- **Key colours** a person picks for their own keys: lilac #B49CFF, sky #7FAEFF, mint #4FD8C8, tangerine #FFA266, bubblegum #FF8FCF, sand #E0C48F. None is red or green, so a key's colour never reads as a state.
- **Themes:** Midnight is the default. Graphite keeps today's grey and blue for people who want it calm. Light, High contrast and the other themes stay, each passing the same contrast checks. High contrast raises `--line-2` to about 3.9 to 1 on the background.
- **Glow** only behind an on-air key and at the top of each screen. Light effects turn both off.
- **Fonts:** the phone page keeps the phone's own font (Noto Sans Devanagari for Hindi on Android), to stay under its size limit. The PC window and the website load IBM Plex Sans and Mono, and the website Host Grotesk for headings, self-hosted and cut down (SIL Open Font License; add its row to the legal checklist first).

## 4. Shared parts, with today's class names

Their sizes, corners, spacing and motion in today's PC, phone and website code: [system.md](system.md), the style guide.

Use these. Don't make a second version of any of them.

| Part | Class today | State | Screen reader and keyboard |
| --- | --- | --- | --- |
| Key | `.key` (with `.pin`, `.folder`, `.hold`, `[data-color]`) | `.on`, `.air` (on air while live), `.muted`, `.busy`, `.done`, `.failed`, styled in `design.css`; `data-state` = rest, pending, air, on, off, failed, nolink does the same | A real button. Toggles use `aria-pressed`. The name includes the state: "Gameplay, on air". |
| Bar | `.bar`, `.bar-key`, `.bar .key.pin` | like keys | Panic is always at one end (Look › Panic side), never needs a hold. |
| Switch | `.toggle` (`aria-checked`); on the PC `.switch-row` checkboxes | `.toggle-word` "On" or "Off" beside it (`aria-hidden`), kept in step by the page | `role=switch`. Violet when on. Never colour alone. |
| Segmented | `.seg button` (`aria-checked` or `aria-pressed`) | one chosen | `role=radiogroup` with radios. Arrow keys move. |
| Tile and card | `.tile`, `.card` | `.selected` | |
| Grouped list | `.group`, `.item`, `.item-label`, `.item-hint` | | Settings and choices, like the phone's own Settings. |
| Sheet | `.sheet`, `.sheet-back`, `.sheet-panel`, `.open` | open or closed | `role=dialog`, `aria-modal`. Focus moves in and comes back. Esc closes. |
| Dialog | `.dialog`, `.dialog-scrim` (`.danger`, `.warning`) | | Asks with a title; names the action; red only to delete or end. |
| Toast | `.toast` (`.success`, `.error`, `.warning`, `.info`) | one at a time | `role=status`; errors `role=alert` and stay about 5 s. Undo inside when it can be undone. |
| Chip | `.chip` | on air, on, off, muted | Text always. |
| Live strip | `.strip` (built in 0.24.0) | `data-live` = on, off, nolink, closed (OBS closed) | A hidden `role=status` line is read politely, never the ticking clock. Tap opens Preview (module 45). |
| Mode strip (new) | `.mode-strip` (practice, panic, no OBS) | shown while the mode is on | `role=status`. Its button names the way out. |
| Code boxes (new) | `.code` with one real input | filled, current, wrong, ok | One numeric input; the boxes are `aria-hidden`. |

## 5. How a key changes state

```text
rest      --tap-------------------> pressed   (look only, 90 ms)
pressed   --send signed press-----> waiting   (words unchanged)
waiting   --150 ms, no answer-----> pending   "Switching…" (or the action's own word: "Unmuting…", "Hiding…")
waiting   --OBS or Windows event--> confirmed "On air" · "Showing" · "On" · "Muted"
pending   --2 s, no answer--------> failed    "Didn't work", and a toast saying why
failed    --3 s later-------------> the last confirmed state
any       --link to the PC lost---> nolink    dashed, "Waiting for PC"
nolink    --link back-------------> the PC sends every state again, then rest
```

- The page never sets a confirmed state from its own press. Only a `state` message does.
- A scene key says **On air** (red) while that stream is live and **Showing** (green) while off air. This sharpens the decision of 22 November, which kept "On air" off a scene key while off air.
- A key with several steps shows "Step 2 of 4" instead of pending, and ends with a result line.
- The old "Still trying…" message is now the key's own pending word. It stays for taps that aren't keys: the bar's Mic, Undo and Panic, the check's buttons, choosing a deck. Those change in their own modules.
- Built in 0.23.0 (`ui/phone/keys.js`, `tests/test_keys_js.py`). Also decided there:
  - A late "yes" after Didn't work is believed: the key shows what OBS confirmed at once. A late "no" changes nothing.
  - A second tap on a key that still waits takes over, without a flicker.
  - With no link, folders still open: they need no PC.

## 6. Effects levels

```css
html[data-effects="light"] {
  --key-top: var(--surface-2);   /* no gradient */
  --key-bottom: var(--surface-2);
  --glow-top: var(--bg);
}
html[data-effects="light"] .pulse { animation: none; }
@media (prefers-reduced-motion: reduce) {
  * { animation: none !important; transition: none !important; }
}
```

Auto picks Light when `navigator.deviceMemory` is 2 or less, `navigator.hardwareConcurrency` is 4 or less, or the first 60 frames average more than 20 ms. The person's choice in Look always wins and stays on that phone. The PC window's hardware acceleration switch uses WebView2's own setting and needs a restart; check it on the owner's laptop before promising it.

## 7. Size budgets

| What | Target | Today (0.21.0) |
| --- | --- | --- |
| Phone page, everything | under 300 KB (CLAUDE.md) | about 145 KB |
| Phone JavaScript (app, lang, icons, sign) | don't grow it without a reason | about 82 KB |
| Phone CSS (design, app) | don't grow it without a reason | about 48 KB |
| One scene picture, 320 × 180 JPEG | under 20 KB | |
| Scene pictures sent | on change; every 2 s only while Preview is open | |
| Level meters | at most 10 a second, only while seen | |
| Laptop app while streaming | under 2% CPU and 100 MB (CLAUDE.md) | unmeasured |
| Tap to answer | under 300 ms (CLAUDE.md) | unmeasured |

## 8. Every screen size, in Chrome 95

No container queries in Chrome 95. Use media queries, plus a size class that JavaScript sets on `<html data-size="…">` on load, resize and turn. Grids read `--cols` and `--key-h` from the size class and the key size from Look. Text size is one `--text-scale` multiplier on every type token, from 1 to 2. Safe areas use `env(safe-area-inset-*)` on the frame, never on single parts.

| Size class | When | Layout |
| --- | --- | --- |
| `small` | width 360 or less, or height 700 or less on anything narrower than 600 | 3 columns, keys 96 px, slim live strip; Levels fold into a sheet |
| `phone` | 361 to 430 wide | the design size (390 × 844), keys 104 px |
| `large` | 431 to 599 wide | 4 columns |
| `side` | height 480 or less | 5 × 2 keys, the bar becomes a rail on the right |
| `tablet-s` | 600 to 899 wide | 5 columns |
| `tablet` | 900 or more | 6 columns and a side panel (chat, or the work panel) |

PC window: at least 960 × 600; under 1100 wide the sidebar shows icons only; at 1440 and wider the content stops at 1200. Website breakpoints: 360, 600, 900, 1200, 1440. At 150% text and more, 3 columns become 2; bar labels stop growing at 150%; names cut off first, state words never.

Safe in Chrome 95: grid, gap in flexbox, `clamp()`, `:focus-visible`, `aspect-ratio`. Avoid `:has()`, container queries, subgrid and the newest colour functions.

## 9. Words, languages, accessibility

| Topic | Rule |
| --- | --- |
| State words | On air, Showing, Switching…, On, Off, Muted, Didn't work, Waiting for PC, Saved, Step 2 of 4 |
| New words from the final pass | Preview first, Next, Put … on air, Test mode, Quiet, Desk sign, Mute everywhere, Bring back, Fix the safe ones, Recent runs, Make it a key, Break, Cue, I'm back |
| Contrast | Text 4.5 to 1 or more; big text and icons 3 to 1; hints use `--text-3`, never darker |
| Targets | 44 px at least, 8 px apart; keys 96 px at Large and Medium; the bar's buttons 56 px |
| Screen readers | Every control is named by its text. State changes are read politely; Panic and Mic Guard at once |
| Keyboard on the PC | Everything reachable with Tab; a 2 px `--focus` ring; Esc closes; Ctrl+K opens the command palette inside the window only |
| Languages | Whole sentences per language, never glued from parts. Key, scene and sound names and chat stay as people wrote them |
| Hindi | The phone's own Devanagari font. No letter-spacing or capitals on Devanagari text (`:lang(hi) { letter-spacing: 0; text-transform: none; }`). Labels may wrap to 2 lines, never 3. Times keep 0 to 9 digits |

## 10. Tests for every screen

- Screenshot tests with Playwright against the stand-in OBS at 360 × 640, 390 × 844, 430 × 932, 844 × 390 and 1180 × 820, and the PC window at 960 × 600, 1280 × 800 and 1920 × 1080; each also with Light effects, reduced motion, 200% text and Hindi.
- States from the stand-in OBS: on air, switching, didn't work, waiting for PC, practice mode, Panic on.
- A contrast test that reads the `design.css` tokens and fails below 4.5 to 1 for text, and 3 to 1 for icons and edges in High contrast.
- Unit tests for the key state machine and every timer (Node, like `tests/test_sign_js.py`).
- Then the owner's test on the old Asus phone, recorded in `spikes/RESULTS.md`.

## 11. Build order

1. Midnight tokens and the shared parts in `design.css` (module 38).
2. The key state machine and its timings, against the stand-in OBS (module 39).
3. The stand-in OBS learns the requests in section 13 (module 40).
4. The phone Deck screen, as the pattern for every other screen (module 41).
5. Then one screen per module, in the order of [modules.md](../modules.md) (modules 42 onward), each with its own pull request.

**The Deck as built (0.24.0), the pattern for the rest:**

- **One key anatomy** (`keyParts` in `app.js`): at the top the icon, and a mark on the right (a folder's arrow); at the foot the name, then the state in words with a dot. A scene key with its picture shows the picture over the whole key, a fade at the foot, and the state as a chip in the corner.
- **Sizes:** `app.js` sets `<html data-size>`; `app.css` reads `--cols` and `--key-h` from it and from Look's key size. Nothing else decides columns.
- **The strip shows only what the PC sends today:**
  - live: the time on air; off air: the scene on screen;
  - the mic, on or muted;
  - the vertical stream, and Rec.
  - The canvas's "No dropped frames" and "5 of 6 ready" wait for the PC to send them (Home and module 48). Until then the strip says nothing about them, rather than guess.
- **Showing stays green** (section 5), where the canvas draws it violet.
- **Levels:** the mic and desktop audio only, on OBS's own fader scale (`core/levels.py`), so the phone's slider sits where OBS's does. On a small phone they live in a sheet behind the Levels button. Hidden on Chat and Sounds, and while the PC is out of reach.
- **No link:**
  - keys turn dashed and say Waiting for PC;
  - the bar's Mic says just Mic;
  - Levels go;
  - Panic says nothing was hidden and names Ctrl+Alt+P on the laptop.

## 12. Checklist for every pull request that touches a screen

- Uses tokens only; no raw colours in page CSS.
- Every state has a word; colour only helps.
- Taps answer within 300 ms; pending shows after 150 ms.
- Nothing shows a state OBS or Windows hasn't confirmed.
- Works at 360 × 640 and on its side.
- Works at 200% text and in Hindi.
- Light effects and reduced motion look right.
- Tap targets 44 px or more.
- Screen reader reads names and states; focus ring visible on the PC.
- Empty, error and loading states are there.
- Words match section 9 and the voice table in brand.md.
- Phone page still under 300 KB.
- Pictures retaken (`npm run pc-shots`, `npm run phone-shots`), modules.md and status.md updated, version raised.

## 13. Flows from the final pass

Every flow shows a result only after its confirm event arrives. Timings are starting values to tune on the owner's laptop and phone.

| Flow | Steps | Watch out |
| --- | --- | --- |
| Panic | On tap, the PC saves a snapshot (scene, camera, mic, sound). Every hide request goes at once; each row on the sheet waits for its own event. A row with no event after 2 s turns red: Didn't work, Try again. Undo restores the snapshot (not the opposite of each step) and waits for events again. Bring back undoes one item. | Panic works with no phone at all: Ctrl+Alt+P, the tray and the panel inside OBS. The phone's No link state says nothing was hidden yet. "Ask first" stays as a setting. |
| Mic Guard | Talking while muted: 1.5 s of steady sound in the last 3 s while OBS says muted. Unmute sends `mic_guard` answer `unmute`; the card says Unmuting… until `InputMuteStateChanged` arrives. Keep muted sends `meant_it` and waits 5 minutes of talking before asking again. Silent: 2 minutes with no sound while live. Pause lasts 10 minutes and turns itself back on. | The PC alert makes no sound (brand.md): OBS could broadcast it. The phone buzzes instead. |
| Before you go live | Each check is `{id, ok, safeFix, manual}`. Fix the safe ones runs only `safeFix` items, together, each waiting for its event. Go live counts down on the phones, then starts the stream. | On air shows only after `StreamStateChanged` says the stream started. Cancel works only during the countdown. Windows pop-ups is a reminder unless Windows can tell us its Do not disturb state. |
| Sound pads | Tap: Starting…, then Playing when `MediaInputPlaybackStarted` arrives. Progress from `GetMediaInputStatus`, at most twice a second, only while playing. Ended: `MediaInputPlaybackEnded`, then a 1.5 s wait if Short wait is on. Quieter music lowers the music input, then puts the saved volume back. | If the app restarts while music is lowered, it puts the saved volume back first. Test mode always shows a banner. |
| Preview first (Studio Mode) | The switch sends `SetStudioModeEnabled` and waits for `StudioModeStateChanged`. Tapping a scene sends `SetCurrentPreviewScene`: it becomes Next. Put … on air sends `TriggerStudioModeTransition`. Pictures: `GetSourceScreenshot`, 320 wide JPEG, every 2 s, only while the page is open. | Studio Mode also changes OBS on the PC; say so the first time it's turned on. |
| Tally, desk sign, chat | Tally: On air from the program scene, Ready from preview, REC from recording. Desk sign: from a key, the focus timer, or a call starting. Chat filters run on the phone: "?" for Questions, paid tags, @name for Mentions. | No link shows NO LINK, never Off air. The desk sign never shows meeting names. Pinned and hidden chat stays on that phone and clears after the stream. |

**OBS requests and events.** `project_control/obs/fake.py` learns each one, with a test, before the app uses it (module 40, done in 0.23.1). `tests/test_fake_obs.py` fails if this table names one the stand-in doesn't know:

| Request or event | Why |
| --- | --- |
| `GetStreamServiceSettings` | The service name for "Going live on". Remove the stream key before anything leaves the PC. |
| `StartStream`, `StreamStateChanged` | Go live, and the only source of On air. |
| `GetStreamStatus`, `GetStats` | Time on air, sending speed, dropped frames on Home. |
| `SetStudioModeEnabled`, `StudioModeStateChanged` | The Preview first switch. |
| `SetCurrentPreviewScene`, `CurrentPreviewSceneChanged` | Next, and Ready on the tally. |
| `TriggerStudioModeTransition`, `SetCurrentSceneTransition` | Put … on air, with Fade, Cut or Swipe. |
| `SetSceneItemEnabled`, `SceneItemEnableStateChanged` | Show or hide a source, with Hiding… until confirmed. |
| `TriggerMediaInputAction`, `GetMediaInputStatus` | Play, stop and progress for sound pads. |
| `MediaInputPlaybackStarted`, `MediaInputPlaybackEnded` | Playing and ended. |
| `GetInputVolume`, `SetInputVolume` | Quieter music while a sound plays. |
| `SetInputAudioMonitorType` | Test mode: monitor only, so viewers hear nothing. |
| `InputVolumeMeters` | Mic Guard's level. Level only, never audio. |
| `OpenInputPropertiesDialog` | "Open mic settings in OBS", from the silent mic alert. |
| `GetSourceScreenshot` | Pictures for Preview and Home. |

**Windows parts to check on the owner's laptop:** Mute everywhere reads the mute back before saying Muted; whether Windows lets us read Do not disturb; the mini deck lets clicks through except on its keys (WebView2 and a borderless game); the mic light never takes focus from the game; Priority notifications are the person's own Windows setting, and the setup links to it.

**Privacy and safety rules added:** the stream key never leaves the PC; the keyboard is never watched (only hotkeys the person sets reach the app); scene pictures exist only while Preview is open and are never saved; the desk sign never shows meeting names; Test mode always shows a banner; Panic and Mic Guard stay free and need no sign-in, ever.
