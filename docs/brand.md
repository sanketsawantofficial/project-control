# Brand and UI rules

Calm, plain-spoken and dark, with one green tally dot as the signature. Trust is the brand: we say only what we can prove, and the app never surprises the person streaming.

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

When we do name Elgato's product, write "Elgato Stream Deck" in full and add once per page: "Stream Deck is a trademark of Corsair Memory, Inc. We are not affiliated."

## Colours

| Role | Name | Hex | Used for |
| --- | --- | --- | --- |
| Background | Ink | #0E0E0F | App and website background |
| Surface | Graphite | #1C1C1E | Keys and cards |
| Line | Slate | #2C2C2E | Borders and dividers |
| Secondary text | Fog | #A1A1A6 | Labels and hints |
| Primary text | Snow | #F2F2F7 | Everything you read |
| Live, all good | Signal Green | #30D158 | The tally dot, on, live |
| Muted, danger | Alert Red | #FF453A (fill #D70015) | Muted mic, Panic, ending a stream |
| Warning | Caution Yellow | #FFD60A | Warnings only |
| Main action off-air | Action Blue | #0B63CE | Main button when not live |
| Links | Link Blue | #409CFF | Links and Back |

Green means on or live; red means muted or danger; yellow only warns; blue is the main button when you're not live.

**Key colours** (chosen per key, decoration only, shown on the icon and a top stripe): purple #BF5AF2, indigo #7D7AFF, teal #40C8E0, orange #FF9F0A, pink #FF7AB8, sand #C8A97E. Never green, red or yellow, so a key's own colour can't be read as *on*, *muted* or *warning*.

- Every text pair passes WCAG 2.2 AA (4.5:1). The tightest are white on the red fill (4.8:1) and red on Graphite (5.0:1), so don't darken the red.
- Key edges are the weak spot: Graphite on Ink is only 1.1:1, and Slate on Ink 1.4:1. On a dim old screen in a bright room the keys can melt into the background. Check on the real phone at low brightness; if the edges disappear, draw the key border in #636366 (3.2:1 on Ink).
- The palette is deliberately familiar, close to the dark-mode colours phones already use. What is ours is the dot, the name and the voice.

## Type and icons

- IBM Plex Sans for words (400–700), IBM Plex Mono for timers and numbers. Both are free under the SIL Open Font License.
- On the phone, ship two weights only, cut down to the characters we use, under 60 KB in total. The phone's own font is the fallback, and is what Hindi uses.
- Outline icons in the Lucide style, 1.8 px stroke. No emoji in the app.
- Logo: a rounded-square key with a green dot in its top-right corner. Before registering it, compare it with other marks built on a rounded square and a corner dot (Instagram's is the best known) and check it at 16 px.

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
- Never guess: show a state only after OBS confirms it. If the answer is late, say "Still trying…", not "Done".
- Alerts never make a sound on the laptop: OBS would broadcast it. The phone buzzes instead.
- Never sell while live: no upgrade prompts during a stream.
- Editing is its own mode, so nothing moves mid-stream.
- Old-phone mode: no animations, slower refresh, screen dims when idle.
- Every control has a text name for screen readers, and text can grow by a third without breaking the keys.
