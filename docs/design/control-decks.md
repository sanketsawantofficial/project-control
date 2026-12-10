# How the leading control decks work (plan 9.1)

Researched 10 December 2026, from each maker's own pages and release notes, and from reviews where the maker says little. The point: what people expect from a control deck that isn't only for OBS, and what we still lack.

## What each one offers

| Deck | Who it's for | What stands out |
| --- | --- | --- |
| Elgato Stream Deck (app 7.x) | Streamers first, now office and editing | Multi Actions (steps with waits), folders, profiles, Smart Profiles (the layout follows the app in front), a plugin and icon-pack store, a profile lists the plugins it needs and installs them in one click |
| Touch Portal | Phone and tablet decks for streamers | Events (when something happens, do something), states and counters on a button, hold actions (push to talk), sliders, ready-made buttons dragged onto a page with a short wizard, many pages |
| Logitech MX Creative Console and Loupedeck (Logi Options+) | Editors and designers | App-specific profiles, dials for fine adjustments, the Actions Ring (shortcuts under the cursor), plugins and icon packs |
| Macro Deck | Free deck in a phone or browser | Triggers (react when OBS starts streaming), pages, plugins for OBS, Spotify, Discord |
| Deckboard | Simple phone macro pad | Quick to set up; the budget pick in reviews |
| Bitfocus Companion | Professional AV and broadcast | Hundreds of device connections, a web admin page; steep to learn |

## The patterns everyone shares

1. **The deck follows the app in front** (Smart Profiles, app profiles). Ours: a deck "comes up by itself" when chosen apps run, or when live. Have.
2. **A key runs steps** (Multi Actions). Ours: multi-step keys with waits. Have; macros with key down and up, repeat and conditions are 9.4.
3. **Folders and pages.** Have.
4. **Ready-made keys and decks** (templates, a wizard, drag a premade control onto a page). Ours: deck templates and a library of actions per app. A gallery with a preview and one-tap add is 9.3.
5. **Keys that show a state** (on, off, a count, a timer). Ours: OBS states, numbers, clocks. Counters, timers and multi-state keys are 9.5.
6. **Hold, long press, two taps.** Have.
7. **Sliders and dials** for volume and brightness. Ours: Levels on the phone. Per-app volume and the sound output are 9.5.
8. **Events and triggers** (when X happens, do Y). Ours: routines. Have the base.
9. **Many apps through plugins and a store.** Ours: built-in actions for meetings, editors, Discord, Slack, media and apps. Other streaming apps are 9.6, local apps and lights are 9.7. No store: nothing is fetched from the internet (privacy, CLAUDE.md), and a plugin system waits until the built-in set proves the shape.
10. **Icon packs.** Ours: about 80 line icons, each meaningful, the same on PC and phone, plus app logos (7.2) and your own pictures. More icons are 7.3.

## What we do that they don't

- Safety for streamers, free forever: Panic, Mic Guard (talking while muted, a silent mic), the check before going live.
- Never guess: a key lights only when OBS has confirmed it.
- No account and nothing leaves the PC and phone; the app never watches the keyboard, so macros are built, never recorded.
- Any old Android phone is the deck: no hardware to buy.

## What this changes in the plan

- 9.2: lead with what the deck is for (work, editing, streaming, gaming, everyday, presenting), as Elgato's Stream Deck and Logitech now do; OBS is one app among many.
- 9.3: templates as a gallery with previews, like Touch Portal's premade buttons and Elgato's profiles.
- 9.5: counters, timers and multi-state keys, the most-used state features in Touch Portal.
- Later: a plugin shape only after 9.6 and 9.7 show what every integration needs.

## Sources

- [Elgato: Stream Deck app](https://www.elgato.com/us/en/s/stream-deck-app), [Stream Deck 7.1.1 release notes](https://edge.elgato.com/egc/sd_content/releasenotes/7.1.1.html), [Elgato help article](https://help.elgato.com/hc/en-us/articles/360028242631)
- [Touch Portal](https://touch-portal.com), [Touch Portal 4.0 change log](https://www.touch-portal.com/blog/post/version-change-log/change-log-version-4-0.php)
- [Logitech: Logi Options+](https://www.logitech.com/en-us/software/logi-options-plus)
- [AlternativeTo: Macro Deck](https://alternativeto.net/software/macro-deck), [Deckboard](https://alternativeto.net/software/deckboard/), [Bitfocus Companion](https://alternativeto.net/software/bitfocus-companion)
