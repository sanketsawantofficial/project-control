# The apps: how they're built

The architecture for steps R2 to R5 of [rebuild.md](rebuild.md). The owner gave a free hand on 27 November 2026 ("full scratch"): the data, the messages and the parts are designed afresh, for the best app we can make. Everything under "Rules that don't bend" in CLAUDE.md still holds.

Only what step R1 lists is built so far. Each part below says which step builds it.

## The parts

```text
Phone app (Kotlin)  <-- encrypted link, home Wi-Fi -->  PC app (Rust)  <-- obs-websocket -->  OBS Studio
                                                             |
                                       the laptop itself: mic level, media keys, tray, shortcuts
```

If the PC app stops, OBS and the stream carry on: we only send commands to OBS.

**The PC app** is one program with no web engine inside. It is a Cargo workspace in `pc/`:

| Crate | What it does | Step |
| --- | --- | --- |
| `deck-core` | The settings and the deck, live state from OBS, Mic Guard's rules, every action, Panic and Undo, the hub, the check before going live. The PC itself is one small interface (`laptop.rs`) with a fake, so all of it is tested on Linux | R1 (signing), R2b to R2d and R2f (built), R3a (the check) |
| `deck-obs` | Our own small obs-websocket v5 client, and a stand-in OBS for tests and for trying the app without OBS. The stand-in answers the same 49 requests as `project_control/obs/fake.py`, and also sends the events real OBS sends that the Python one skips (the virtual camera, a paused recording, a saved replay). `find.rs` reads OBS's own settings file for its port and password, as the current app does | R2a, R3a (built) |
| `deck-link` | The phone link: the encrypted server, pairing, sign-in, and a stand-in phone for tests. The OBS panel's page on 127.0.0.1 comes with R3 | R2e (built) |
| `deck-system` | The laptop itself, behind small interfaces with fakes: mic level and mute, media keys, tray, shortcuts, notifications. The real ones are Windows-only | R3 |
| `deck-app` | The engine that starts everything (`engine.rs`, tested without a window), and the Slint window on top of it | R1 (first window), R3a (the engine, built), R3 |

**The phone app** is Kotlin with Compose Multiplatform, in `phone/`:

| Module | What it does | Step |
| --- | --- | --- |
| `shared`, `link` | The connection, pairing, sign-in and messages | R1 (signing), R4 |
| `shared`, `deck` | The deck as the PC sends it; key states and their timers (the rules of `keys.js`) | R4 |
| `shared`, `ui` | Every screen, in Midnight, with IBM Plex; English and Hindi | R1 (first screen), R4 |
| `androidApp` | Android 6 and newer: the camera for the QR code (CameraX and ZXing), haptics, keeping the screen on | R1 (first app), R4 |

iPhone later reuses `shared` whole; only the camera and the few phone-only parts are new.

**The website** is Astro in `site/`: plain pages built ahead of time, TypeScript, no server. Netlify builds it (R5).

## The link between phone and PC

The current app signs the phone's messages but sends everything in the clear, and the PC's messages to the phone are not signed. The new link encrypts every message both ways with TLS, so nobody on the Wi-Fi can read the chat or the scene names, or fake what the PC says. Step R2 builds the PC side, R4 the phone side.

- **The PC's identity.** On first start, the PC app makes its own certificate (P-256, kept in its settings folder). The phone trusts that one certificate for that PC and no other, checked by its SHA-256 fingerprint.
- **Finding the PC.** The PC announces itself on the home network (mDNS, `_ctrldeck._tcp`) with its name and fingerprint. A paired phone tries the PC's last addresses first, then looks it up by fingerprint if the router gave it a new one.
- **Pairing with the QR code (the main way).**
  1. The QR code holds the PC's addresses and port, its fingerprint, and a one-time pairing ticket: 16 random bytes, good for one phone and 5 minutes.
  2. The phone connects, checks the fingerprint, then sends the ticket and its own name.
  3. The PC answers with the phone's id and a new 32-byte secret, over the encrypted link.

  The phone stores the secret sealed (AES-GCM) by a key in the Android Keystore, which never leaves it (plan 5.24, `SealedSecret.kt`); a secret kept plain by an older app is sealed and the plain copy removed the first time 0.75.0 opens.
  The secret never appears in the QR code, so a photo of the screen is useless once the ticket is used or old. The QR code is a link to the download page with everything after `#`, so a phone without the app opens the download page, and the part after `#` never leaves the phone.
- **Pairing without the camera.**
  1. The phone lists the PCs it finds, and the person picks one.
  2. Both screens show the same 6-digit number, and the person taps Yes on the PC only if they match, as Bluetooth does.
  3. The number comes from random values from both sides, and the phone commits to its value before it sees the PC's. So someone else on the Wi-Fi can't make the two numbers match, except by a 1-in-a-million chance.
- **Signing in, every time.** The PC sends a fresh challenge. The phone answers with HMAC-SHA256 of it under its secret: the signing that `tests/vectors/signing.json` pins down in Python, Rust and Kotlin. A wrong answer closes the link. The PC still turns away taps faster than a person can make.
- **Messages.** JSON, one per WebSocket frame:
  - Each request from the phone has an id, and the PC answers it with done or failed and why.
  - The state comes whole when the phone connects, then as changes.
  - A version number goes with the first message both ways, and an old phone app is asked to update.
- **Speed.** TLS costs a little once per connection, not per tap. The tap targets in CLAUDE.md stand.
- **Android 6.** It speaks TLS 1.2 with the ECDHE-ECDSA AES-GCM ciphers, which the PC offers next to TLS 1.3.

The phone can never create a key that runs a program, a shortcut or a website: the PC checks every key a phone sends against the safe list.

### The link, as built (step R2e, `pc/link`)

The Kotlin phone app follows this exactly. `pc/link/src/phone.rs` is a stand-in phone that does it in Rust, and the tests drive the PC with it. All binary values are base64url without padding.

| Who | Message | What it holds |
| --- | --- | --- |
| PC | `hello` | `v` (2), `pc` (the PC's name), `challenge` (16 random bytes, new for each connection) |
| Phone | `auth` | `v`, `phone` (its id), `proof`: HMAC-SHA256 with its secret of `deck-auth/1`, a newline, the challenge, a newline, the PC certificate's fingerprint |
| Phone | `pair` | `v`, `ticket` (from the QR code), `name` |
| Phone | `pair_start` | `v`, `name`, `commit`: SHA-256 of `deck-pair-commit/1` then the phone's 16-byte nonce |
| PC | `pair_nonce` | `nonce`: the PC's 16 bytes |
| Phone | `pair_reveal` | `nonce`: the phone's 16 bytes, which must match the commit |
| PC | `pair_wait` | Both screens now show the code: the first 4 bytes (big-endian) of SHA-256 of `deck-pair-code/1`, the fingerprint, the phone's nonce and the PC's nonce, modulo 1,000,000, as 6 digits |
| PC | `paired` | `phone` (its new id), `secret` (32 bytes), `name`. The phone is signed in at once |
| PC | `welcome` | `v`, `phone`, `name`: signed in; the app's own messages follow |
| PC | `refused` | `kind` and `text`. Every kind closes the link except `too_fast` |

- **The fingerprint** is SHA-256 of the PC certificate (DER). The phone refuses any other certificate.
- **Refusals:** `version` (update the app), `unknown_phone` and `bad_proof` (pair again), `ticket` (used or older than 5 minutes), `busy` (one pairing by numbers at a time), `declined`, `timeout` (2 minutes), `malformed`, `too_fast` (over 40 messages a second; that one is skipped).
- **Limits:** port 8780 or the next free one up to 8789 (the current app uses 8765 onward); 64 KiB per message; 10 seconds to finish TLS and the first message.
- **The QR code:** `https://krez-control.netlify.app/pair#v=2&h=<addresses>&p=<port>&f=<fingerprint>&t=<ticket>&n=<PC name>`.
- **Worked examples** of the code and the proof are in `tests/vectors/pairing.json`, made by `scripts/link-vectors.mjs` from this spec with Node's own crypto (`scripts/link_vectors.py`), so Rust and Kotlin are each checked against an implementation that isn't theirs.
- **The phone's side, so far** (R4, `phone/shared/.../link/Pairing.kt`): reading the QR code's link (`readInvite`, which turns away a newer version, a bad port, a short ticket or no address), the commit and the six digits, and the sign-in proof, each checked against `tests/vectors/pairing.json`. SHA-256 and HMAC come from the system's own library. `Session.kt` is the phone's side of one connection as messages only: on `hello` it sends `auth` (paired), `pair` (QR ticket) or `pair_start` (numbers, committing first); it shows the code on `pair_nonce` and reveals its nonce; `paired` and `welcome` sign it in; a refusal says whether to pair again, update, or carry on (`too_fast`). Tested message by message. `model/Deck.kt` reads the `deck` message (pages, folders, the bar, colours, which keys need OBS or a hold) and says what each key shows from the `state` message by the PC's own rules (`key_state` in `pc/app/src/words.rs`): On air, Showing, Muted, On, Recording, Live, OBS is closed, never a guess. `Connection.kt` (in `jvmAndroidMain`, shared by Android and the jvm tests) carries it: OkHttp's WebSocket over TLS whose only trusted certificate is the PC's, by its SHA-256 fingerprint (`PinnedTrust`); the PC's addresses are tried in order. `ConnectionTest` runs against the real PC link (`pc/link/examples/stand_in_pc.rs`) over real TLS: pairing with the QR ticket, signing in again with the secret, the deck arriving, Panic answered, a wrong certificate refused. The Android app (`phone/androidApp`) puts it together: scan the QR code (zxing, as the current Android app), keep the pairing in the app's private storage (never backed up), sign in by itself on every start and every 3 seconds while the PC is away, and show the Deck live with Panic, Undo and the PC's answers. Since then: finding the PC again by its announced fingerprint when its address changes (`PcFinder`, Android's NsdManager), pairing without the camera (pick the PC from the list, both screens show the six digits), Mic Guard's warnings as a red banner with a buzz and I meant it, deck chips (`profile`), Levels in steps of 10 with Mute (`level`), and folder keys opened on the phone. Next: Go live and the check from the phone, Sounds, Chat, and the phone's Look. The Deck screen itself is built (`ui/DeckScreen.kt`): the deck's name and a top line in words (On air: scene, Off air, OBS is closed), page tabs, keys at least 96 dp tall with their state in words and a dot, keys that end a stream held rather than tapped, and Panic always at the bottom.
- **Finding the PC** (`pc/link/src/announce.rs`, R3c): the PC announces `_ctrldeck._tcp` on the home network with TXT `v` (2), `f` (the fingerprint) and `n` (the PC's name), and nothing else. A phone pairing without the camera lists what it finds; a paired phone finds its PC again by `f`.

### The hub, as built (step R2f, `pc/core/src/hub.rs`)

Once a phone is signed in, the hub turns its messages into OBS work and answers, and OBS's events into news. `pc/link/src/glue.rs` runs it over the link, each message on its own so a key running its steps never holds up Panic.

| From | Message | Answer |
| --- | --- | --- |
| Phone | `press` (`id`, `deck`, `key`, `checked`, and `slot`: `long_press`, `double_tap` or `shift` for a key's other jobs; none for a tap. A slot the key doesn't have fails, never runs the tap instead. A push to talk key sends `ptt`: `down` when held, `up` when let go; a plain tap fails, and a phone whose link drops while holding is muted) | `progress` (`step`, `of`, `wait`) for keys with steps, then `ack` (`id`, `ok`, `toast`, `check`, `pressed`: the key's label, for first run's Try it on the PC) |
| PC | `deck` carries `look`: `accent` and `link` as `#RRGGBB` (through the PC's contrast guard) and `contrast` (`soft`, `normal`, `high`); with a dark look other than Midnight, also `surfaces` (`bg`, `surface1` to `surface3`, `line2`, `text` to `text3`, each `#RRGGBB`; the phone takes all or none). Null when Settings › Look › Use on phones too is off. A light look (Daylight) stays on the PC |
| Phone | `panic`, `undo` | `ack`, then `state` with `canUndo`. `panic` may carry `only`: `mic`, `camera`, `scene` or `sound`, to run just that part of Panic's own steps (`panic_only` in `pc/core/src/hub.rs`); never a new step. A part Panic doesn't do is refused in words |
| Phone | `mic_guard` (`answer`: `meant_it`) | `ack`, then `alert_clear` to every phone |
| Phone | `mic_guard` (`answer`: `unmute`) | Unmutes the mic Mic Guard watches (Windows' mic with OBS closed). The `ack` is ok only once OBS says the mic is on; otherwise "Didn't work". OBS's change clears the alert |
| Phone | `mic_guard` (`answer`: `quiet`) | A silent mic: "I'm quiet on purpose", no silent-mic alert for 5 minutes, its alert cleared; talking while muted still warns |
| Phone | `desk_sign` (`sign`: one of the four desk signs) | `ack`: every phone whose job is Desk sign shows it (a `job` to each) and the PC saves it; refused when no phone is a desk sign. Sent by the focus timer (with Desk sign follows focus on) and the tablet's Work panel. A `sign.set` key does the same |
| Phone | `mic_guard` (`answer`: `mic_settings`) | A silent mic: opens the mic's own settings window in OBS on the PC (`OpenInputPropertiesDialog`); nothing on the stream changes |
| Phone | `mic_guard` (`answer`: `pause`, `resume`) | `pause`: no Mic Guard alert for 10 minutes (talking while muted, a silent mic, a too loud one), its alerts cleared, then on again by itself; `state` carries `guardPausedUntil`. `resume`: on now. The check names a paused Mic Guard, and its fix turns it back on |
| Phone | `profile` (`name`) | `ack`, then `deck` and `state` to every phone |
| Phone | `level` (`which`: `mic` or `desktop`; `volume` 0 to 100, or `mute`) | `ack` with no words; the slider moves when OBS confirms |
| Phone | `mic` | `ack`: the bar's Mic mutes or unmutes the mic Mic Guard watches |
| Phone | `go_live` (`vertical`) | `ack`: the stream starts after the person saw the check |
| Phone | `fix` (`what`: `unmute`, `replay`, `micguard`, or `safe` for every one of those the check asks for, at once) | `ack` with `check`: what still stands between the person and going live, and `passed`: the words of every check that passed |
| Phone | `picture` (`which`: `program` or `preview`) | `ack` with `scene` and `image` (a 320-wide JPEG data URL from `GetSourceScreenshot`), to that phone only. The Preview page asks about every 2 s while open, never two at once, and its answers never toast |
| Phone | `transition` (`name`) | `ack` and `state` with `transition` and `transitions`: OBS's transition to on air, only one OBS lists |
| PC | `sounds` (`sounds`: each `id`, `name`, `group`) | the board as phones see it: sounds kept off the phones left out, never a file or a path. A `sound` tap within 600 ms of the same one plays once |
| PC | `key_picture` (`id`: 16 hex digits, `png`: base64) | A key's own picture (`icon` is `picture:<id>`), 96 px at most: to a phone as it connects, and to every phone when a deck shows one it hasn't had. Never a path; until it arrives the key shows its usual icon |
| Phone | `plan` (`parts`: each `name`, `minutes` 1 to 240, `scene` or none; at most 30) | `ack`, and every phone gets the `deck` again with `plan`: the show plan, kept in the deck file |
| Phone | `plan_start`, `plan_next`, `plan_stop` | `ack` (`Now: Intro`, `The show plan is done`) and `state`: `plan_start` and `plan_next` put the part's scene on air when OBS has it |
| Phone | `break` | `ack` and `state`: ends a break key's break, putting back the scene that was on air; fails when no break runs |
| Phone | `mark` | `ack`: a mark for After the stream (and a chapter when OBS records one), only while live |
| PC | `state` carries `planRun` (`index`, `for`: ms since the part began), `breakFrom` and `breakLeft` (ms) while a break runs, and `keyWords` (`{keyId: {text, tone}}`, `tone` `on` or `over`) for show plan and break keys; sent once a second while either runs |
| Phone | `sound_test` (`on`) | `ack` and `state` with `soundTest`: Test mode, board sounds to the streamer's headphones only (OBS monitor only); kept in memory, so a restart puts sounds back on stream |
| Phone | `preview_first` (`on`), `preview_scene` (`scene`), `on_air` | `ack` and `state`: Studio Mode on or off, a scene into Preview (only with Studio Mode on and a scene OBS has), Preview out on air with OBS's transition |
| Phone | `scene` (`scene`) | `ack` and `state`: the show plan's Next puts a scene OBS has on air; refused for a scene OBS doesn't have |
| Phone | `numbers` | `ack` with `numbers`: `liveFor` (seconds), `dropped`, `frames` and, from the second look 2 s or more later, `kbps`, all from OBS's `GetStreamStatus`; `{}` while the stream is off. Asked about every 2 s only while a number key is on screen; never toasts |
| Phone | `quick` (`what`: `clip`, `mute_everywhere` or `end_stream`) | `ack` and `state`: the phone's Quick Settings tiles and live notification (module 53). Each name stands for one built-in action (`replay.save`, `mic.all.toggle`, `stream.stop` for Panic's Hold to end the stream; `quick_action` in `pc/core/src/hub.rs`); anything else is refused ("That isn't something a tile can do"). A phone never names an action itself |
| Phone | `rename_me` (`name`), `forget_me` | Look › This phone (module 49), handled by the app, not the hub, as the PC's own Phones page would: `rename_me` gives this phone a new name (each name once; `ack` "This phone is now called …" with `name`, the name as the PC kept it, or why not). `forget_me` answers `ack` "Unpaired", then unpairs that phone and closes its link with `refused` `unknown_phone`; the phone forgets its pairing |
| Phone | `health` (`battery` 0 to 100, `charging`, `network`: `wifi`, `cable` or `other`, `android`, `app`, `effects`, `light`) | How this phone is (Phones and Home on the PC; module 67), handled by the app, not the hub: on sign-in, when its effects change, and about once a minute. Only plain values, cut short; no answer |
| Phone | `tapMs` on any message | The test report (plan 8.14): one tap's time from touch to the PC's answer (which waits for OBS), riding on the next message. The PC keeps it only while Settings › Test report is on; nothing leaves the PC |
| PC, Phone | `ping` (`t`), `pong` (`t`) | Every 5 s to each connected phone; the phone answers `pong` with the same `t` at once, quietly. The PC shows the time it took as Answers in … ms |
| PC | `effects` (`effects`: `Auto`, `Full` or `Light`), `identify` (`name`) | Phones › Effects sets the phone's Look › Effects as if picked there (it answers with `health`); Identify shows the phone's name full screen for 3 s with a buzz |
| PC | `deck` | The deck in use: pages and keys with `id`, `label`, `icon`, `kind`, `needsObs`, `hold`, what a key's light follows (`scene`, `source`), and `slots` (`long_press`, `double_tap`, `shift`: each its `label` and `icon`). Never what a key runs |
| PC | `job` | What this phone opens on, picked on the PC's Phones page: `job` is `deck`, `chat`, `tally` (with `scene`), `sign` (with `sign`, one of the four desk signs), `clock` or `helper`. Sent when that phone signs in (only if a job was ever picked for it on the PC, Deck included, so a phone that was away still follows) and when its job changes; no phone learns another's. The phone shows it as if picked there; anything it doesn't know is ignored |
| PC | `state` | OBS's confirmed state (as the live state gives it), `canUndo`, `second` (two-way keys on their second job), `profile`, `now`, `guardPausedUntil` (seconds since 1970) while Mic Guard is paused, `nowPlaying` (`{id, name}`) while OBS says the board's own source is playing (from `MediaInputPlaybackStarted`, until `MediaInputPlaybackEnded` or a stop), `preview`: Studio Mode's preview scene, only while Studio Mode is on and OBS has named it (the tally's Ready), `studio` (Studio Mode on or off) and `scenes` (every scene, in OBS's order) |
| PC | `you` (`name`) | This phone's name as the PC keeps it: on sign-in, and when it's renamed on the PC's Phones page. Look › This phone shows it |
| PC | `alert`, `alert_clear` | Mic Guard's alerts, with `kind` and `text`; with OBS closed and Teams or Zoom open, talking while muted also has `app` (the call program's name, from the running programs' file names, read every 5 s only while Windows' mic is watched) |
| PC | `voice` (`db`) | "Your voice right now": the mic's level in dB, about five times a second, only while Mic Guard's talking alert shows. A number only |

- **The deck has an id that changes with every change**, and a press for an old deck is refused ("The deck changed. Try again."), so a phone can never press the wrong key.
- **End to end:** a test pairs a stand-in phone over TLS 1.2, presses a key, and checks OBS changed, the phone heard it from OBS, and Panic and Undo work, all through the real link and hub.

### The check before going live (step R3a, `pc/core/src/precheck.rs`)

The twin of `project_control/core/precheck.py`, part of the safety net (free forever). It reads only what the live state already follows, so it is instant: practice mode, a muted or silent mic, the break scene on air, the replay buffer off while the deck has a Clip key, Mic Guard off. Each line says what's wrong, and where the PC can put it right in one tap, how (`fix`, `fixWords`).

- A key that starts the stream asks it first. If something is wrong, its `ack` says "Not live yet:" with the first problem and carries every problem in `check`.
- `go_live` then starts the stream anyway: the person's call. `fix` puts one problem right, waits for OBS to confirm, and answers with what's left.
- Panic's sheet (module 46): Panic's `ack` carries `items`, one per Panic step, `{item, words, ok, problem?}`. `ok` comes from OBS's own answer to that step's request in the batch, never from the tap. The runner keeps each step's undo request with its `item`, so `bring_back` (`item`) puts back that one thing and leaves the rest of Undo; `panic_again` (`items`) retries only the steps that failed and adds their undo to the last Panic's. Settings' `panicAskFirst` (off by default) reaches the phone in the `deck` message; Ctrl+Alt+P, the tray and the panel inside OBS never ask.
- `fix` `safe` (module 48) runs the safe fixes (`SAFE_FIXES` in `hub.rs`: unmute, replay, micguard; none can put anything on air) together with `tokio::join!`, each waiting for its own confirmation, and says "Fixed 2 of 2" or "Fixed 1 of 2." with the first failure. Every `ack` that carries `check` also carries `passed`, for the phone to fold away. Older phones ignore it.
- The phone's countdown (Off, 3, 5 or 10 s, kept on each phone) runs on the phone alone: `go_live` is sent only at zero, so Cancel never has to undo anything. The phone says Going live… until a `state` message says that canvas is `live`.
- The PC's Home shows the same list, every line, passed ones ticked.

### The engine, as built (step R3a, `pc/app/src/engine.rs`)

Everything the PC app does, without its window, so all of it is tested on Linux (`pc/app/tests/engine.rs`, 19 tests: the stand-in OBS, a stand-in phone over the real link, and real files in a folder of their own).

- **OBS:** it reads OBS's own settings file for the port and password, then knocks. When OBS closes it says so, and looks again every 3 seconds until OBS is back.
  - Passwords are tried in this order: one given at start, OBS's own file, one typed on the PC (`obs-password.txt` in the app's folder), one typed in the current app. A stale one never locks OBS out.
  - A deck for work only never looks for OBS.
  - If the app falls behind OBS's events, it asks OBS for everything again.
  - Mic Guard's meters are asked for only while Mic Guard is on.
- **The phones:** the PC's certificate and the paired phones are kept in the app's folder, so a phone trusts the same PC after a restart.
  - The QR code gets a fresh ticket every 4 minutes while it is shown, and a new one as soon as a phone uses it.
  - Matching numbers wait for Yes on the PC.
  - Phones can be renamed (each name used once) and forgotten.
- **The deck:** loaded at start. On first start, the current app's decks are offered once (bring them over, or start fresh). A file from a newer app is never written over.
  - A deck saved on the PC reaches every phone and the file.
  - A phone switching decks, or turning Mic Guard on from the check, is saved too: the hub says so with `Outgoing::Settings`.
- **The window** draws one `View` (OBS in words, the confirmed state, the check, alerts, phones, the QR link, the pairing question, the deck, the latest answer) and calls the engine.
  - Its own requests go to the hub under the name `pc`, as a phone's would. Panic on the PC works with no phone at all.
- **Stopping** lets the phones go and leaves OBS as it is: the stream carries on.
- **The app itself** (`main.rs`) runs the engine on two small threads and the window on the main one.
  - `--practice` uses the stand-in OBS.
  - `--obs-port` and `--obs-settings` are for an OBS the settings file can't find (a portable one).
  - Until the Windows parts arrive (R3f), keys that act on the PC itself say they come in the next update.

### The window, as built (step R3b, `pc/app/ui`, `ui.rs`, `words.rs`)

The Midnight look of `docs/design/build-guide.md`, in Slint, drawn by its software renderer.

- **`theme.slint`:** the Midnight tokens and the outline icons (the phone's set, 24 px grid).
- **`parts.slint`:** the shared parts. A button (primary, danger for Panic, warn for a fix), a chip with words and a dot, a card, a sidebar place, the check's ring, a toast, the mode strip. Keyboard focus shows a ring only when it came from Tab.
- **`home.slint`, Home (module 62):**
  - the greeting;
  - a headline that says the state in words;
  - Panic, Undo and Go live;
  - while live, OBS's own figures: time on air, dropped frames, sending speed, Mic Guard;
  - the check before going live, with a ring and its one-tap fix;
  - the mic and Mic Guard, the phones, "What happened" and the decks.
- **Go live with something unready** asks first, listing what's in the way: "Go live anyway" or "Not now".
- **Under 1100 px wide** the sidebar shows icons only.
- **`about.slint`:** the app's promises, the fonts and where every part's licence is listed (Slint's notice is the badge on the website).
- **The engine adds** "What happened" (the last 30 lines) and, while live only, OBS's stream figures every 2 seconds.
- **`words.rs`** turns the view into every word on Home, so the words are tested without a window (`tests/words.rs`). `ui.rs` only copies them to the window and sends its buttons to the engine.
- **The type** is IBM Plex Sans and Mono, cut down to Latin and embedded (`ui/fonts`, with its licence).
- **Pictures without a screen:** `examples/shots.rs` runs the real engine against a stand-in OBS and a stand-in phone, and draws every state of the window with Slint's software renderer. `scripts/pc_shots.py` keeps the ones the owner's Studio shows (`docs/design/pc/`).

### Phones, as built (step R3c, `pc/app/ui/phones.slint`)

- **The list:** every paired phone, online first. Each has its status ("Online", "Seen 5 minutes ago") and when it was paired.
  - Rename: each name is used once.
  - Remove asks first, then the phone stops at once.
- **Add a phone:** the QR code, drawn dark on white with a quiet edge (it decodes to the pairing link).
  - "Don't show this on stream" is in words beside it.
  - It shows "Waiting for a phone…", how to pair without a camera, and the PC's address and port.
  - The ticket renews while shown, and leaving the screen puts the code away.
- **Matching numbers** ask in a window of their own, on any screen: the phone's name, the six digits in two groups, No or "Yes, pair it".
- **Home's Phones card** links here ("Manage", "Add a phone").

### The Deck and its editor, as built (step R3d, `pc/app/ui/deck.slint`, `editor.rs`)

- **Viewing:** the decks and pages as tabs, and the keys as the phone draws them: icon, name, colour stripe and state in words, from OBS's confirmed state only.
  - A click runs the key through the hub, as a phone would, on the deck the phones show. Another deck can be put on the phones from here.
- **Editing** (`editor.rs`, tested without a window) works on a copy, and only Save sends it.
  - Keys: add (from the action library), name, colour, change what it does, fill in its fields, move earlier or later, remove (asks first).
  - Pages and decks: add, rename (a deck's name used once), remove (never the last).
  - Save checks the copy as the deck file is checked (`deck::parse`) and names each problem by deck, page and key; nothing is saved until it passes.
- **The action library:** every action, searchable by words and group, with "PC only" on keys that open apps, files, websites or shortcuts. Only the PC's editor can make those (CLAUDE.md).
- **Fields** offer OBS's own scene and source names, fetched when the editor opens. A name OBS doesn't list is kept and offered, so nothing is lost.
- **Icons:** `pc/app/src/icons.rs` is the phone's `icons.js`, generated by `scripts/export_current_app.py`. A test fails if they differ, or if an action names an icon the set lacks.

### Settings, as built (step R3e, `pc/app/ui/settings.slint`, `setup.rs`)

- **Each change saves by itself:** the window changes a copy of the settings (`setup.rs`, plain functions tested without a window), the engine saves it whole, and a toast says what went wrong if it can't.
- **Sections:** Profile (your name), OBS Studio (use OBS, look again, OBS's password kept on this PC only), Panic (safe scene, mute the mic, mute desktop sound, other steps), Mic Guard, Before you go live, Security, Privacy (where the settings file is), About, Remove and reset.
- **Panic:** the safe scene is a scene step with a Cut, always first; the mute switches add or remove a mute step for OBS's own mic and desktop sources.
- **Mic Guard:** on or off, which mic, how long talking while muted and silence while live wait, and how loud counts as talking (-70 to -10 dB, in half-dB steps).
  - While Settings is open the engine asks the hub for the mic's last meter level ten times a second (`Engine::watch_level`), and OBS sends meters even with Mic Guard off; when Settings closes, both stop. Only a number, never sound.
- **Remove and reset:** forget every phone; Start over (default settings, `welcomed` false, no phones, the log cleared). Both ask first, in the page.

### The Windows parts, as built so far (step R3f, `pc/system`)

- **deck-system** is the only crate with Windows calls and `unsafe`, each with a SAFETY note. Its rules (shortcut names, which window wins, mute or unmute) are plain Rust, tested on Linux; the Windows calls are compiled for Windows (`cargo clippy -p deck-system --target x86_64-pc-windows-msvc`).
- **Ctrl+Alt+P runs Panic** in any app (`RegisterHotKey`): Windows reports only the app's own shortcuts, so the keyboard is never watched. A shortcut another app holds is named once; Panic stays on Home and the phones. `deck-app/src/shortcuts.rs` has the interface and a fake.
- **Laptop keys** (`deck-app/src/laptop.rs`, `WindowsLaptop`), as the current app does them: shortcuts and media keys with `SendInput` (the current app's key names), typing as Unicode, programs and websites with `ShellExecute`, `LockWorkStation`, sounds (.wav with `PlaySound`, MP3 with MCI; a new sound stops the last), bringing an app to the front (the frontmost window of the first matching target, an Alt tap so Windows allows it), and Windows' own mute on the default microphone, read back after each change.
- **The tray** (`deck-system/src/tray.rs`): the app's icon by the clock. A click opens the window; its menu has Open, Panic and Quit. Closing the window hides it, so phones and Ctrl+Alt+P keep working; Quit ends the app (OBS and the stream carry on). If Windows won't show the icon, closing the window quits, as on other computers.
- **The mic's level from Windows** (`deck_system::mic::level`): the default mic's peak, 0 to 1, from Windows' own meter; a number only. Windows' meter moves only while some app has the mic open.
- **Done (0.41.0):** while OBS is closed and Mic Guard is on, the engine reads Windows' level and mute every 200 ms (`follow_windows_mic`) and the hub's `windows_mic` raises or clears the same "talking while muted" warning. While OBS is open, OBS's mute counts; opening OBS clears the Windows warning and hands back. A call app's own mute isn't read.

### The installer (step R3g, `installer/pc-setup.iss`)

- Inno Setup, for this Windows user only (no admin password), Windows 10 and newer, 64-bit.
- Its own AppId and folder. If the first Python app is still installed for this Windows user, Setup removes it first (its shortcuts had the same names; its deck file stays, so the decks can come over). Shortcuts that builds before 0.41.0 made with "(new app)" after the name are removed.
- One file, `deck-app.exe`; shortcuts: Start menu, "try without OBS" (`--practice`), and, if ticked, the desktop and start with Windows.
- **Checked in GitHub's Windows build** (`apps.yml`, pull requests into `main`): build it, install it silently, check the files and the Start menu shortcut, run the installed app's `--version`, uninstall it, check the app is gone.
- **Not yet:** the app's own icon (the installer and the tray use Windows' default for now), and putting the installer on the download page (R6).

### First run (step R3i, `FirstRun` in `pc/app/ui/app.slint`)

- Shown while the welcome isn't answered (`welcomed` false: a new PC, or after Start over), and while the current app's decks wait to come over.
- **Bring your decks over?** names the decks and counts the keys, says the current app's file isn't changed and phones pair again; Bring them over or Start fresh (`Engine::answer_import`).
- **Welcome** says whether OBS is open (and that the app finds it by itself), where Panic is (Home, the phone, Ctrl+Alt+P), and offers Pair a phone (opens Phones with the QR code) or Later. Either answer sets `welcomed`.

## The OBS panel

OBS docks are web pages, so the PC app serves a small panel page on 127.0.0.1 only (R3h). Any web page in the person's browser can try to reach 127.0.0.1. So the panel's address carries a random key that the page must give before anything else, and the PC checks where the page came from.

Built so far (step R3h, `deck-link/src/panel.rs`, `deck-app/src/panel.rs`):

- **Address:** `http://127.0.0.1:47821/panel?k=<key>`. The port is fixed and the key is made once and kept in `panel.key` in the app's folder, because OBS saves the dock's address. A damaged key file is replaced.
- **Every request is checked** (`panel::check`, 5 tests): the Host must be 127.0.0.1 or localhost on that port (this stops DNS rebinding); the key must match, compared without leaking how much matched; the live connection must come from the panel's own page (Origin). Anything else gets a bare 403.
- **The page** shows Panic, Undo when there is something to undo, whether OBS is connected, and the mic, all as plain text. It is sent with a strict Content-Security-Policy (`connect-src 'self'`).
- **The live connection takes two commands, Panic and Undo**, and nothing else. The panel can never run a key, change a deck or pair a phone. A test checks that a hostile page can't connect, and that Panic from the panel mutes the mic through OBS.
- **Settings › OBS** shows the address with a Copy button, and how to add it in OBS (Docks, Custom Browser Docks). It says to keep it private, because it can run Panic.

## Settings and data

Built in step R2b (`pc/core`: `deck.rs`, `store.rs`, `actions.rs`).

- **Where:** `%APPDATA%\project-control\pc\deck.json`. The current app keeps its own files in `%APPDATA%\project-control\`, so the two never touch each other's.
- **The deck file** is the current app's settings file (version 2) plus one thing, version 3: every deck, page and key has its own random id, not a position. Moving a key never breaks a phone's view, an Undo or the favourites count.
- **Every mic at once** (`pc/core/src/runner/mics.rs`): what "Mute the mic everywhere" muted lives in `muted-mics.json`, beside `deck.json`, as the names of OBS's mics, and is gone once they are on again.
- **Favourites' counts** (`pc/core/src/usage.rs`, 0.64.0) live in their own file, `usage.json`, beside `deck.json`: per deck and per key id, how many times it was pressed and the day of the last press, nothing else. Never in the deck file, so never in a backup or a shared deck. The hub sends a count only after the phone's answer; the engine writes the file off to the side, one change at a time. Settings › Privacy › Forget the counts and Start over delete it.
  - A missing or broken id is given a new one, and so is the second of two keys with the same id (a copy made by hand). The file is then saved, so ids never change from one start to the next.
- **Every value is checked as the current app checks it**, with the same words for each problem, so a deck that loads in one loads in the other.
- **Files are written whole or not at all** (a temporary file, then a rename). A broken file is moved aside with the time in its name, never deleted; a file from a newer app is left alone. Backups you can restore come with the screens (R3).
- **Actions are a closed list.** Before the switch it is generated from the current app's list (`scripts/export_current_app.py`), and a test fails if the two differ.
- **Bringing the current app's decks over:** the PC app reads the current app's settings file once, without changing it, and gives every key its id. A test imports a full deck file written by the current app (`tests/vectors/decks/current-app.json`: 9 decks, every kind of key and setting) and checks that, ids aside, it writes it back field for field. Phones pair again, because the link is new.

## Never guess

OBS is the truth. The PC app asks OBS for everything when it connects, then follows OBS's events. A key is on only when OBS says so, and the phone shows the PC's view, never its own guess. If OBS closes, every OBS key says so.

Built in step R2c (`pc/core/src/live.rs`). The live state has no task of its own: the app hands it each OBS event and gets back exactly what changed (the state, an alert raised or cleared, a vertical clip saved), so phones hear only of real changes. If the app falls behind OBS's events, it asks OBS for everything again.

## Mic Guard and Panic

- **Mic Guard** reads a sound level only; nothing is recorded. It takes the mic's level from OBS's own meters, or from Windows when OBS isn't open. Its rules (talking while muted, a silent mic while live, the mic check) live in `deck-core` (`micguard.rs`, built in R2c), tested with made-up levels: numbers only.
- **Panic** is one action that hides the stream at once: the safe scene, the mic muted. Undo puts it all back. It is on the phone, in the tray, and on Ctrl+Alt+P. Target: fully hidden in under 300 ms.
  - Built in step R2d (`pc/core/src/runner.rs`), as the current app does it: one OBS batch with a Cut (found by its kind, so a translated OBS works), the streamer's own transition put back after it, and Undo for exactly what Panic changed.
  - A step that fails doesn't stop the rest: hiding most things beats hiding none.
  - Panic also stops a key that is in the middle of its steps.

Both stay free forever.

## The laptop itself

Every Windows-only part sits behind a small interface with a fake, so the tests run on Linux:

- mic level and mute (Windows Core Audio);
- media keys, sent only: the app never watches the keyboard;
- the tray, and our own two shortcuts (Windows' RegisterHotKey);
- notifications.

The installer is Inno Setup, for this user only and without administrator rights, so it adds no firewall rule: Windows asks once, when the app first listens for phones, and the Phones page says how to fix a network Windows calls Public. It closes a running copy before an update and opens it again after a quiet one, and "start with Windows" is one Run entry that Setup and the app's own switch share.

## Speed and size

The targets are CLAUDE.md's: under 2% CPU and 100 MB of memory on the laptop while streaming, the tap and Panic times, and the phone app open in under 2 seconds. How the apps aim for them:

- **The PC app:** no web engine; Slint's software renderer, so no graphics driver is needed; work only when something happens, never a busy loop.
- **The phone app:** Compose, shrunk by R8 in release builds.

Nothing is claimed until it is measured on the owner's laptop and phone and recorded in `spikes/RESULTS.md`.

## Tests

- **Rust:** the stand-in OBS and a stand-in phone drive the PC app end to end on Linux.
- **Kotlin:** the shared code is tested on Java; screens with Compose's test tools.
- **Across the languages:** `tests/vectors/` holds worked examples that Node, Rust and Kotlin all check. Signing is there now; the pairing number and the messages follow in R2.
- **GitHub Actions:** `apps.yml` runs the Rust checks on Linux, builds the PC app on Windows, builds the Android app and builds the website, on every pull request that touches them.
