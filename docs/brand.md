# Brand and UI rules

Calm, plain-spoken and dark, with one green tally dot as the signature. Trust is the brand: we say only what we can prove, and the app never surprises the person streaming.

## Identity (the brand board, plan 4.28)

A first draft for the owner to look at before anything changes. It writes down what the apps and the website already do, so every new screen, store page and post feels like one brand. Research: Elgato (hardware-first, "for creators", dark product shots), Discord (a playful voice, one strong colour, a mascot), Notion and Linear (calm, exact, few colours, motion that explains), Raycast (keyboard-fast, a gradient mark on black), Spotify (one colour owned everywhere, bold type, a sound). What the strong ones share: one sentence they exist for, one colour they own, one moment people remember, and rules they keep everywhere.

| | |
| --- | --- |
| **Who it is for, and why we exist** | People who stream, work or play on one ordinary laptop: we turn the phone they already have into a control deck, and catch their mistakes before anyone sees them. |
| **Personality, in three words** | Calm, honest, quick. |
| **What we promise** | Safety stays free forever (Panic, Mic Guard, the check). Nothing leaves your laptop and phone. We are never in the stream's path: if we stop, the stream carries on. We show only what OBS confirmed, and say only what we measured. |
| **What we never do** | Shout (no exclamation marks in warnings, no "Upgrade now!"), guess a state, track people, bundle someone else's sounds, or slow an old laptop. |
| **The story, short** | A streamer on a low-end laptop kept talking while muted and forgetting the replay buffer. A spare phone became the deck that switched scenes and, more importantly, warned them first. |
| **Signature moment** | The Panic press: one big red key, everything hidden in under 300 ms, Undo brings it back. Second: Mic Guard's "You're muted. You started talking." |
| **Colour** | Black and near-black surfaces; our own orange gradient (#FFB347 to #F7931E to #E8620F) for the brand, the main button and the chosen thing; red only for Panic and live; green only for "OBS confirmed it". Never colour alone. |
| **Type and shapes** | IBM Plex Sans and Mono; square keys with soft corners; the KZ mark: a deck key on a rounded square. |
| **Glow and motion** | One warm glow behind the hero and the chosen key; motion short and calm, explaining a change, never decoration; all of it off under Reduce motion. |
| **Sound** | Our own two tones made in code (plan 4.29): Panic two notes going down, a press one soft tick; off by default. |
| **Pictures** | Only the real apps' screens (npm run pc-shots, phone-shots), never mock-ups; the dummy person is Riya. |
| **Everywhere the same** | The website, the store pages, posts and both apps use these words (the voice table below), this colour and the real screens. Name searches and trademarks stay in stage 6. |

## Name

The product is called **KreZ Control**, said "Crazy Control" (owner's choice, 20 November 2026). Keep the name in `APP_NAME` only, never hard-coded in screens, so it can still change with one line.

No check has been run on "KreZ Control" yet. "Control" is a plain word, so the protectable part is "KreZ"; search for that alone as well. Before paying for a domain, a store name or a trademark filing, run the five checks below and get a trademark lawyer's view.

Earlier names:

- "KreZ Pad" (20 November 2026, a few hours). Replaced by the owner's choice.
- "EZ Dock" (16 to 20 November 2026). A first look found EZ DOCK registered in the US for floating boat docks, not for software. Replaced by the owner's choice.
- "Deckhand", dropped: it is a registered US trademark for software.

A name passes when all five are true:

1. Nobody has registered it for software in India, the US or the EU (classes 9 and 42).
2. It is free in the Microsoft Store, on Google Play and on GitHub, with a matching domain.
3. It is easy to say and spell in English and Hindi, and means nothing rude in either.
4. It is unusual enough to protect. A made-up or unexpected word beats a plain description.
5. It doesn't contain "OBS", "Twitch", "YouTube" or Elgato's "Stream Deck".

## Words we use

| Say | Don't say | Why |
| --- | --- | --- |
| control deck (or stream controller when it is about streaming); your deck | stream deck (for our product) | "Stream Deck" is Corsair's trademark for Elgato's product |
| works with OBS Studio | OBS in our name or icon | OBS's own naming rules |
| safety net; watches your back | co-pilot | Microsoft uses Copilot for its AI, and people would expect AI |
| a free alternative to an Elgato Stream Deck | the best stream deck app | Naming their product in a fair comparison is fine; borrowing it isn't |

One word for one thing: the glossary in docs/design/system.md (plan 4.27). Every word users read is in docs/strings.md (`npm run strings`), checked against these rules by `tests/strings.test.mjs`.

When we do name Elgato's product, write "Elgato Stream Deck" in full and add once per page: "Stream Deck is a trademark of Corsair Memory, Inc. We are not affiliated."

## Colours

Midnight (final designs, 27 November 2026): ink surfaces with a violet undertone, one vivid violet for doing things, brighter lights, and candy colours for people's own keys. Every token, with today's value beside the new one, is in [design/build-guide.md](design/build-guide.md#3-colours-midnight).

| Role | Name | Hex | Used for |
| --- | --- | --- | --- |
| Background | Ink | #0A0912 | App and website background, with a soft violet glow (#1A1530) at the top of each screen |
| Surface | Night | #15131F, #1D1A2A, #28243A | Cards; keys and raised tiles; pressed and selected |
| Line | Dusk | #262233 (cards), #332F45 (keys) | Borders and dividers |
| Primary text | Moon | #F0EEF8 | Everything you read |
| Secondary text | Haze | #ACA7C0, hints #918BA8 | Labels and hints |
| Action and safety | Volt Violet | #6B4EF6 (words #B3A4FF) | The main button, links, focus, switches that are on, safety notes |
| Live, on air, muted | Signal Red | #E5484D (words #FF9B96; Panic fill #C42A33) | The tally, on air, a muted mic, Panic, ending a stream |
| On | Signal Green | #33C08A (words #74E3B2) | On, ready, saved: not live |
| Check this | Amber | #F5B83D (words #FFD27A) | Warnings only |
| Brand moments | Volt gradient | #7458FF → #B44FF0 → #FF6FA8 | The website's big moments, the app icon, the first-run welcome. Never a state |

Red means live, on air and muted, the way YouTube and Twitch show live (changed in the version 2 designs; it used to be green), and a solid red fill is for live and Panic alone. Amber warns and marks a problem to fix: a field that's wrong, a check that failed, a step that didn't work. Delete and Remove keep red words on a plain button, so they never look like Panic (flow review 33, 17 December 2026). Green means on. Violet acts. Every state also has a word.

**Key colours** (chosen per key, decoration only, shown on the icon and a top stripe): lilac #B49CFF, sky #7FAEFF, mint #4FD8C8, tangerine #FFA266, bubblegum #FF8FCF, sand #E0C48F. Never red or green, so a key's own colour can't be read as *live* or *on*.

- Every text pair passes WCAG 2.2 AA (4.5:1): white on violet 5.2:1, violet words on ink 9.1:1, hints on the lightest surface 4.6:1, white on the Panic fill 5.6:1.
- The brand gradient's light end can't carry white words (2.6:1). Buttons with words use the deeper one: #6B4EF6 → #9B3FE6 → #C93A78, at least 4.8:1 everywhere.
- Themes: **Midnight** is the default; **Graphite** keeps the old grey and blue for people who like it calm; **Light** and **High contrast** too. Each phone picks its own.
- Key edges stay the weak spot on dim old screens: keys use the Line 2 edge and a top highlight. Check on the real phone at low brightness; High contrast raises the edge to about 4:1.

## Type and icons

- IBM Plex Sans for words (400–700), IBM Plex Mono for timers and numbers. Both are free under the SIL Open Font License.
- On the phone, ship two weights only, cut down to the characters we use, under 60 KB in total. The phone's own font is the fallback, and is what Hindi uses.
- Outline icons in the Lucide style, 1.8 px stroke. No emoji in the app.
- Logo (owner, 18 December 2026): a deck key whose outline opens at the bottom right, where the owner's KZ sits, with a shaded face and an orange status light in its top-right corner, on a black tile. Before registering it, compare it with other marks built on a rounded square and a corner dot (Instagram's is the best known); it is checked at 16 px (a small version for 40 px and under).

## Voice

| Say | Don't say |
| --- | --- |
| Clip saved — last 30 seconds | Success! Your clip has been saved! |
| You're talking, but your mic is muted | ERROR: Audio input muted |
| OBS missed a few frames | Rendering lag detected (0.4%) |
| Lost the laptop. Reconnecting… | Connection failed (error 1006) |
| The BRB page can run itself with Pro | Upgrade now! Limited time! |

Lead with what happened, then what to do. Use the streamer's own words (their scene names, "mic", "cam"). No exclamation marks in warnings.

## UI rules

- Mic and Panic sit in the same place on every live screen. The slot between them is the streamer's choice, Cam by default.
- Keys at least 96 px tall at the Large and Medium sizes; Small (4 across) and List (one per row), chosen on the phone, are at least 56 px. Every tap target at least 44 px.
- Never colour alone: every state also has a word or an icon.
- Every tap answers within 300 ms with a short message.
- Never guess: show a state only after OBS confirms it. If the answer is late, the key says what it's doing ("Switching…", "Unmuting…") after 150 ms, and "Didn't work" after 2 s. Never "Done" early.
- Alerts never make a sound on the laptop: OBS would broadcast it. The phone buzzes instead.
- Never sell while live: no upgrade prompts during a stream.
- Editing is its own mode, so nothing moves mid-stream.
- Old-phone mode: no animations, slower refresh, screen dims when idle.
- Every control has a text name for screen readers, and text can grow to double size (Look › Text size) without breaking the keys.
