# Design system

One set of rules for the phone, the laptop app and the website, so the three look like one product. The code is `project_control/ui/phone/design.css`. The phone page and the laptop window load it at `/design.css`, and the website build copies it. Brand colours and voice are in [brand.md](../brand.md); this page says how they are used.

## Principles we follow

From Apple's Human Interface Guidelines and the Laws of UX (Yablonski, lawsofux.com):

| Principle | What it means here |
| --- | --- |
| **Clarity, deference** (Apple) | The content is the keys, the chat and your sounds. Chrome stays quiet: one accent colour, flat surfaces, no decoration that competes with a key's state |
| **Consistency** (Apple), **Jakob's law** | A button, a tile, a sheet and a toggle look and behave the same on every screen and every surface. We use patterns people know from their phone's Settings: grouped lists, segmented controls, switches, bottom sheets |
| **Safe areas** (Apple) | Nothing sits under the phone's status bar, notch, rounded corners or home indicator: every edge uses `env(safe-area-inset-*)` |
| **44 pt targets** (Apple), **Fitts's law** | Every tap target is at least 44 px; the most used ones (keys, Mic, Panic) are much bigger and sit where the thumb rests |
| **Hick's law**, **Miller's law** | Few choices at a time: settings are grouped (at most about seven rows per group), the most used first; rare and risky things go last |
| **Doherty threshold** (400 ms) | Every tap answers within 300 ms (brand rule). Anything that takes longer shows a skeleton shimmer, never a blank screen |
| **Von Restorff** | Only what matters stands out: red for live, on air, muted and Panic; green for on; amber for warnings; violet for the one action. Everything else is neutral |
| **Aesthetic-usability** | A calm, finished look makes the app feel easier and more trustworthy, which matters for a new brand |
| **Tesler's law** | The app carries the complexity: OBS's address and password are found by themselves, decks come from OBS's scenes, setup is a wizard |
| **Peak-end** | The end of a task gets a clear, short confirmation ("Clip saved", "Paired") |

## Tokens

Three layers: raw colours (the brand palette), **semantic tokens** that components use, and themes that only change semantic tokens. A component never names a raw colour.

| Token | Meaning |
| --- | --- |
| `--bg`, `--bg-2`, `--sunken` | The page behind everything; the sheet behind; fields, tracks and segmented backgrounds |
| `--glow-top`, `--glow-a`, `--glow-b` | The soft glow at the top of each screen; each theme's own glows |
| `--surface-1`, `--surface-2`, `--surface-3` | Cards and tiles, a raised tile, a pressed or selected tile |
| `--key-top`, `--key-bottom` | A key's soft gradient |
| `--line`, `--line-2`, `--line-strong` | Hairlines and card edges; key edges; edges that must stay visible (3.2:1 on the background) |
| `--text`, `--text-2`, `--text-3` | Main text, secondary text, hints |
| `--accent`, `--accent-hi`, `--accent-lo`, `--accent-text` | The main action (violet), its top and bottom, and words on it |
| `--accent-soft`, `--accent-line`, `--accent-glow` | Selected fill and edge; the main button's glow |
| `--live`, `--live-text`, `--live-soft`, `--live-line` | Live, on air and muted: the dot, red words, red fills, red edges |
| `--ok`, `--ok-text`, `--ok-soft`, `--ok-line` | On, ready, saved (not live) |
| `--danger`, `--danger-text`, `--danger-fill`, `--danger-soft`, `--panic` | The same red, for risky buttons; Panic and End stream only |
| `--warn`, `--warn-text`, `--warn-soft` | Check this |
| `--safety`, `--safety-soft` | Notes about the free-forever safety net |
| `--brand`, `--brand-strong` | Brand moments only, never a state; the deeper one can carry white words |
| `--link` | Links and Back |
| `--focus` | The keyboard focus ring |
| `--space-1` … `--space-8` | 4, 8, 12, 16, 20, 24, 32, 48 px |
| `--radius-s`, `--radius-m`, `--radius-l`, `--radius-pill` | 10, 14, 20 px, round |
| `--text-xs` … `--text-xl` | 12, 14, 16, 20, 28 px |
| `--shadow-1`, `--shadow-2` | A raised tile; a sheet or popup |
| `--speed`, `--ease` | 160 ms, one easing curve for all motion |

**Themes:** Dark (the start), Light, Midnight, Neon Sunset, Forest. A theme is a class on `<body>` (`theme-light`…) that changes semantic tokens only. Green, red and yellow keep their meaning in every theme. **High contrast** raises lines and secondary text.

## Components

| Component | Class | Rules |
| --- | --- | --- |
| Button | `.btn` + `.btn-primary`, `.btn-secondary`, `.btn-plain`, `.btn-danger`; `.btn-s`, `.btn-l` | One primary button per view. 44 px tall (36 px for `.btn-s` on the laptop only). Words say what happens: "Add sounds", never "OK" |
| Tile | `.tile` | The one shape for keys, sounds, decks, feature cards: `--surface-1`, `--radius-l`, a `--line` edge, `--shadow-1` when raised. A selected tile gets `--surface-3` and a ring |
| Card | `.card` | A group of related things on the laptop and website. `--radius-l`, `--space-5` padding |
| Grouped list | `.group` with `.row` | Settings, Look, choices: rows of 52 px, a label on the left, a control on the right, a hint under the group |
| Segmented control | `.seg` | Two to four short choices that change at once. Selected = raised surface |
| Toggle | `.toggle` | On/off that applies at once. Never a tick box for a setting |
| Sheet | `.sheet` | A bottom sheet on the phone, a centred panel on the laptop. Title, content, one primary action at the bottom; a handle on the phone |
| Toast | `.toast` | One line, bottom, 2.5 s: what happened. Red only for a failure |
| Badge | `.badge` | A count or a short word on a tab |
| Skeleton | `.skeleton` | A grey shape with a soft shimmer where content is coming; no shimmer with reduced motion |
| Field | `.field` | A label above, the box, a hint below; 44 px tall |

**Icons:** outline, 24 px grid, 1.8 px stroke, round ends (Lucide style), from one set (`icons.js`). 20 px in lists and buttons, 24 px on keys. The same action has the same icon everywhere.

## Patterns

- **Order by use.** The most used thing first: on the phone, keys, then Sounds, then Chat; in Look, how the deck looks, then what this phone does, then the rest. On the laptop, Home, Deck, Sounds… and Settings grouped from everyday to rare.
- **Setup is a wizard.** First run: what you'll use it for, OBS, your phone, done. Each step has one question, a Back and a Continue, and a progress dot.
- **Loading:** a skeleton of the real layout until the first data arrives; never an empty page or a spinner alone.
- **Empty states** say what will be here and the one action that fills it.
- **Risky actions** (Start over, Delete, Forget phones) are red, last in their group, and ask once with the exact consequence.
- **Motion:** 160 ms, one curve; none with reduced motion or Old-phone mode.

## Feedback: toasts and dialogs

Every action answers, and the answer looks the same everywhere (owner, 22 November 2026: "like a React toast").

| Type | Looks | When |
| --- | --- | --- |
| **Success** | green stripe, white check in a green circle | Something you did worked: "Key saved", "Backed up", "Sounds stopped" |
| **Error** | red stripe, cross | It didn't work, and why, in plain words. Stays longer (about 5 s); tap to close |
| **Warning** | amber stripe, ! | Worth knowing before it bites: "Unpin one first" |
| **Info** | blue stripe, i | News the app gives by itself, tips, "Still trying…" |

- In code: `toast(text, true)` is an error, `toast(text, false)` (the answer to something done) a success, `toast(text)` or `toast(text, null, 'info')` news.
- One toast at a time; the newest replaces the last. Bottom centre on the phone, bottom right on the laptop.
- Words always say it; the colour and icon only help.

**Dialogs** replace the browser's own confirm and prompt boxes (`ask()` in desktop.js):

- A title that asks ("Delete this backup?"), one line on what happens, then **Cancel** and the action, named for what it does ("Delete", "Restore", "Quit"), never "OK" alone.
- The action is red when it deletes, with a bin icon; amber for a change that can be undone; blue to type a name.
- Enter answers, Esc or a click outside cancels, and focus goes back where it was.
- Ask only before something that can't be undone or loses work. Everything else just happens, with a success toast.
