# Brand and UI rules

Calm, plain-spoken and dark, with one green tally dot as the signature. The name is a working name: keep it in `APP_NAME` only, never hard-coded in screens.

**Never** put "Stream Deck" (Elgato's trademark) or "OBS" in our product name or icon. Say "works with OBS Studio".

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

Green means on or live; red means muted or danger; yellow only warns; blue is the main button when you're not live. Text pairs pass WCAG 2.2 AA (4.5:1).

## Type and icons

- IBM Plex Sans for words (400–700), IBM Plex Mono for timers and numbers. Both are free under the SIL Open Font License.
- Outline icons in the Lucide style, 1.8 px stroke. No emoji in the app.

## Voice

| Say | Don't say |
| --- | --- |
| Clip saved — last 30 seconds | Success! Your clip has been saved! |
| You're talking, but your mic is muted | ERROR: Audio input muted |
| OBS missed a few frames | Rendering lag detected (0.4%) |
| Lost the laptop. Reconnecting… | Connection failed (error 1006) |

## UI rules

- Mic, Cam and Panic sit in the same place on every live screen.
- Keys at least 96 px tall; every tap target at least 44 px.
- Never colour alone: every state also has a word or an icon.
- Every tap answers within 300 ms with a short message.
- Editing is its own mode, so nothing moves mid-stream.
- Old-phone mode: no animations, slower refresh, screen dims when idle.
