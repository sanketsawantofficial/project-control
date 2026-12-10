# Decisions

A short log of what we decided and why, newest first. When a decision changes, add a line here and update the matching doc in the same pull request.

## 10 December 2026: one numbered plan; main only for large batches

- **Owner: "make a proper arrangement so we don't repeat things; proper numbering; main only for major batches or when I say, since GitHub builds are limited."** `docs/plan.md` is now one list in eight phases with fixed numbers (1.1, 4.2…), each wish once, and an Inbox that maps every wish to its item. Work goes into `develop`; `develop` goes into `main` only for a large batch or when the owner asks.
- GitHub's setup was checked and is already lean: checks only on pull requests into `main`, a second push cancels the first run. Checking the Windows code from Linux was tried and doesn't work (its C parts need Microsoft's tools), so the Windows build stays in the check, where it also installs and uninstalls the app.

## 10 December 2026: AMOLED Black is the default look

- **Owner (two dashboard pictures): "I like that clean look and AMOLED black; add that theme as default, apart from dark."** AMOLED Black (`amoled` in `pc/core/src/looks.rs`) is first in the list and the default. How the best true-black themes do it: a #000 background so OLED pixels switch off; raised surfaces in neutral greys stepping up like Apple's dark system colours, so edges show without borders; soft white words (#F5F5F7), since pure white glares on black; no tinted glow. The contrast guard checks every pair (its strong outline was raised to pass 3 to 1).
- Midnight, Graphite, Deep sea, Daylight and Neon Coast stay. A setup that never picked a look moves to AMOLED Black, since the default was never saved; a picked look is kept.
- Fixed with it: Daylight and Neon Coast were dropped when the settings were read back, so they reset to Midnight after a restart. Every known look is kept now, and a test proves it for each.

## 10 December 2026: research first, one list, one command

- **Owner: "first check the industry standard, then do the thing properly, and check it; don't just do work and walk away."** Every step now follows the five points at the top of `docs/plan.md`: research (WCAG 2.2 AA, Nielsen, Material 3, Fluent 2), build it whole, walk the flow, check, mark done.
- **Owner: "if I tell you something during a task, add it to the to-do and carry on."** New wishes go into the Inbox in `docs/plan.md`.
- **Owner: "save tokens, plan better, remove old code step by step."** `npm run check` runs every check and prints one line each (the log only on failure); `--changed` runs only what a change touches. The clean-up is steps C1 to C7 in the plan.
- **What's new on the website** now shows the release notes from `status.md` instead of pull request titles, so it never shows a placeholder.

## 10 December 2026: no Python in the repo

- **Owner: "Python we already removed, then why 111 Python checks? We have to remove them."** The first app left on 3 December, but the repo's own checks and build helpers were still Python. They are now Node, which the website already needs, with no packages:
  - `npm test` at the top runs `tests/*.test.mjs` with Node's built-in test runner (96 checks: links, the timeline, brand words, the product name in one place, the three apps' colours and icons, the signing and pairing examples, contrast, the Slint badge, the version check, the network guard). `tests/no-internet.mjs` keeps the rule that a check may talk to this computer only.
  - `scripts/product.mjs`, `version-check.mjs`, `link-vectors.mjs`, `pc-shots.mjs`, `phone-shots.mjs` replace the Python scripts. `link-vectors.mjs` writes `tests/vectors/pairing.json` byte for byte as the Python did, so Rust and Kotlin still answer to an implementation that isn't theirs (Node's crypto).
  - The licence check now also reads the Windows-only Rust packages, which the Python one skipped.
  - Each check was proved to fail by breaking what it guards: a link, a brand word, the name typed in code, a colour, the badge link, a licence row, a worked example, the roadmap total.
  - Gone: `pyproject.toml`, `requirements-dev.txt`, ruff, the `.venv` in cloud sessions, and the first app's Python rows in the legal checklist (Git keeps them). Code comments that say which first-app file a part was ported from stay, as a record.

## 5 December 2026: branches and replies

- **Owner: "for development put dev branch, all feature, theme, module branches we will put in dev and dev will merge in main".** Every branch starts from `develop` and merges back into it; only `develop` merges into `main` (CLAUDE.md, How we work).
- **The "Next: Max / Next: Normal" last line is gone** (owner: "remove totally, I don't need this any more"). Replies are plain.

## 5 December 2026: a style guide, two new looks, the key editor as a side panel, Slint's notice on the website (0.66.0)

- **Owner: "make proper theme guide for all platforms … like Apple have style guide".** `docs/design/system.md` is rewritten as one style guide for the PC, the phone and the website: principles, colour tokens by meaning with their name on each platform, the looks, type, a 4 px spacing scale, three corner sizes (10, 14, 18 px), motion, icons, parts, words and accessibility. It describes what the code does; the old page described the Python app.
- **Corners and spacing are tokens everywhere:** `Theme.radius-s/m/l` and `space-1` to `space-8` on the PC, `Radius` and `Space` in `phone/.../ui/Tokens.kt`, the same steps as `design.css`. The PC's 8/10 px corners became 10, 12/14 became 14, 16 became 18; the phone's the same. Dots and switches keep their round ends.
- **Owner: "theme for light dark and all, also GTA 6 … special theme like that".** Two looks: **Daylight** (light) and **Neon Coast**, an original special look (dark teal, a sunset-pink accent, **Coast pink**, picked with it). No game's name, logo or art: a special look must have an original name. On a light look, red, green and amber words go darker (`live_text`, `ok_text`, `warn_text` per look) and the link is worked out per accent (`link_for`), so every word still reaches 4.5:1 and links 7:1; tests check every look. The std widgets follow the look (`Palette.color-scheme`).
- **Phones follow a dark look's surfaces** (`surfaces` in the deck message's `look`, all or none). Daylight stays on the PC: the phone is a deck in a dim room and its keys are drawn for dark surfaces.
- **Owner: "for edit key we have to make right sidebar like dock thing which will come when we are doing things".** The key editor and the action library moved from a fixed column into a panel that slides in from the right when a key is picked (200 ms, none with Reduce motion or Light effects). The keys make room for it when they still fit beside it; on a small window it slides over them. Done or Esc closes it.
- **Owner: "slow effects and minimal looks".** Hover and press fade (120 ms, `Theme.quick`); things that move take 200 ms (`Theme.calm`); both are 0 with Reduce motion or Light effects. Hard-coded dark colours (dialog backdrop, shadows, toast) became tokens, so the light look is right everywhere.
- **Icons** were already round-ended and round-joined (1.8 px, 24 grid) on all three; nothing changed.
- **Owner: "that slint option mention on website not in app … small … on a different page like terms or privacy".** Slint's Royalty-free 2.0 licence (section 2) is met by either its AboutSlint widget in the app's About screen, or its official badge on the public page the app is downloaded from. We now use the badge only: Slint's own `MadeWithSlint-logo-whitebg.png`, unchanged, 28 px tall in the download page's footer, linked to a **Made with Slint** section at the top of the licences page. The About screen keeps one line saying every part is listed on the website. `tests/test_site_slint.py` fails if the badge leaves the download page or changes. The licences page now lists the Rust, Kotlin and Astro parts instead of the old Python ones.
- **Not done:** the website has no light mode yet (design.css has an old `theme-light` block, unused by the Astro pages); the phone's warn colour and focus ring aren't tokens yet.

## 5 December 2026: Sounds and Chat as tabs, a settings sheet on the phone, a grouped sidebar (0.65.0)

- **Owner: "we want chat and sounds page also and they should be rearrangeable … in edit page we can add < >".** Sounds and Chat sit in the same strip as the deck's pages (Main, Vertical…), on the PC's Deck page and on the phone. The order was already kept per deck (`tabOrder`, `hideTabs`, 22 November) but nothing used it since the rebuild; now `Profile::tabs` and `move_tab` read and write it, and the phone reads `tabs` from the deck message. In Edit deck every tab has **‹** and **›**; moving a page past a page swaps them in the deck itself, anything else changes `tabOrder`. **Hide on phones** takes Sounds or Chat off that deck's phones. The PC has no chat of its own, so its Chat tab says what the phone shows there and links to the channels in Settings; its Sounds tab links to the Sounds page. Chat is a tab only when a channel is set, and not on a tablet, which keeps chat beside the keys.
- **Each phone can still order its own tabs** (Look's page list now holds Sounds and Chat too). Tabs a phone has placed take the places they held on the PC's strip, in the phone's order; the rest stay where the PC put them, so an older phone order of pages keeps working and still sees the PC move Sounds.
- **Owner: "for mobile we can give settings btns so it will open dock from bottom".** The phone's Look chip became a sliders button at the top right that opens **Look and this phone** as a sheet from the bottom (85% of the screen at most, a handle, Close, a tap on the dimmed part closes it). Built from Compose foundation only: no new package. No slide animation, for old phones. Android's Back button doesn't close it yet.
- **The PC sidebar:** the name at the top, **Find anything** (opens Ctrl+K's palette, so it can be found without the shortcut), two groups (**Stream**: Home, Deck, Sounds, Routines; **Set up**: Phones, Settings) and a short accent bar beside the page open. Hover shades come from the look (`Theme.hover`) instead of a fixed dark colour, so the light looks hover correctly.
- **Mobbin** was asked for screens to compare against and refused: it needs a paid plan. The patterns used are the common ones (a bottom sheet with a handle; tab arrows while editing; grouped side navigation).
- **Cleanup:** `docs/status.md` keeps the last three releases; older notes are in Git history and here. Gradle 9.9.1 is put first on PATH in cloud sessions (`scripts/cloud-setup.sh`): the image's Gradle 8.14 can't build the phone app. A Slint warning (`close` shadowing a built-in) is gone: the mini deck's callback is `put-away`.

## 5 December 2026: favourites, the contrast test and every screen size (0.64.0)

- **Favourites are back, as the 21 November decisions set them.** The PC counts how many times each key was pressed and the day of the last press, per deck, nothing else, in its own file (`usage.json`) beside the settings file: never in the settings file, so never in a backup or a shared deck. Counted: a press that worked, from a phone, the Deck page, Ctrl+K or the mini deck. Never counted: **Try this key**, scene keys, Panic, Undo, routines. The Deck page asks **Put your favourites first?** only after 14 days and 30 presses on the deck, with at least two keys pressed 5 times or more, never while live; **Move them** puts up to four at the front of the first page, each swapping places with the key that was there (so a full page never overflows); **Not now** rests it 14 days. **Settings › Privacy › Suggest my favourites** (on to start with) stops the counting; **Forget the counts** deletes the file; Start over deletes it too. Counting never slows a tap: the hub sends the count after the phone's answer, and the PC writes the file off to the side. Push to talk counts once per hold. Why now: the privacy page already promised Forget the counts, and the app didn't have it.
- **The contrast test** reads the colour files both apps are built from (`tests/test_contrast.py`), and the Rust looks test checks every look and accent: words 4.5 to 1 on every surface, icons, status colours and edges 3 to 1. It found three misses, fixed in the colours, not by loosening the test: the strong edge line (a switch's outline, a drop box) was 2.98 to 1 on cards, now #6B6681 (and lighter in Graphite and Deep sea); the dimmest words on the sidebar's selected row were 4.498 to 1, the row now #292539; white words on a hovered main button were 3.99 to 1, so a hovered button now goes darker instead of lighter, in every accent.
- **Every screen size is measured on the phone** (`EverySizeTest`): 360 × 640, 390 × 844, 430 × 932, 844 × 390 and 1180 × 820, each key size, then 200% text, then Hindi. Every key is laid out and measured: 96 dp tall or more at Large and Medium, 56 dp at Small and List, and inside the screen's width. It uses Compose's test library, in the tests only (Apache-2.0). The PC's Deck page is pictured at 960 × 600, 1280 × 800 and 1920 × 1080.
- **Not done here, and not claimed:** the owner's measurements on the laptop and the Asus, the Hindi words checked by a Hindi speaker, and screens 59 and 78 on real hardware. The owner's "all working fine" on 5 December was on the download site's build, 0.59.0, since 0.63.0 can't reach `main` until GitHub's billing is fixed.

## 5 December 2026: batch 10, the website and the last part-built screens

- **Did this help uses Netlify Forms**, the only thing on the website that sends anything. Pressing Yes or No sends the help page's name and the answer; nothing is sent unless pressed, and no cookie is set. Netlify keeps each answer with the request's internet address and browser type, as it does for any form: the privacy policy and the note under the buttons say so. The site's `form-action` rule went from `'none'` to `'self'` so the form can post to the site itself. The privacy policy and the help page's table say so. The owner turns on form detection once in Netlify (`docs/website.md`).
- **Try it here is a pretend deck in the browser**, in the one small script the site already loads. It sends nothing and names no number.
- **A snippet from Ctrl+K is copied, not typed.** The palette lives in the PC app's own window, so typing would land there. It says "Snippet copied. Paste it with Ctrl+V."
- **Hold pop-ups while live holds only good news**: a PC answer that says it worked. Failures, Panic's and Undo's answers, Mic Guard and the show plan's cues always show.
- **Make it a key suggests only from what OBS said happened** (scenes put on air twice or more, clips saved, marks), and only what the deck in use has no key for, three at most. **Next time** is one note, shown as a passed line in the check before going live, so it never holds anyone back.
- **The home screen widget shows only what the PC confirmed.** Without the link it says Not connected and offers only Open. The app redraws it when its words change and when it starts. One gap is left on purpose: if Android closes the app by force mid-stream, the widget keeps its last picture until Android's next redraw (every 30 minutes, Android's shortest) or a tap on it, which redraws it and answers Not connected. Panic is never on it.
- **The mini deck's gaps let clicks through** with a Windows window region (only the top strip and the keys take clicks), and See-through is the whole window at 180 of 255.
- **Phone pictures for the website are drawn from the app's own screens** on Linux (Skia's Linux library, a test-only package under Apache-2.0), so they always match the app.

## 5 December 2026: the show plan lives on the PC (modules 52, 60, 76)

- **The PC keeps the show plan and its clock**, in the deck file as `plan`. Before, each phone kept its own, so two phones (or a key) could disagree on the part. A phone made plan goes to the PC once; after that every phone follows the PC's.
- **Phones count down on their own clock.** The PC sends how long the part has run (`planRun.for`, in ms), never a time of day, so a phone's clock being off doesn't matter. The buzz at one minute and at zero stays the phone's.
- **Plan and break keys get their words from the PC** (`keyWords` in the state), sent once a second only while a plan or a break runs, then not at all. That keeps the PC's work small on an old laptop.
- **A break key finds its scene by name** (BRB, Break, Be right back) unless one is picked on the key, and comes back to the scene that was on air. It works on a key of its own only, like Run a routine and Show plan: next part.
- **Recent runs are kept in their own file** (`recent-runs.json`, the last 20), never in the deck file, so a shared deck never carries them.
- **Mark from chat** adds the same mark as a Mark key (and a chapter when OBS records one); it never sends the chat line anywhere.

## 5 December 2026: your own pictures on keys (module 71)

- **Pictures are copied, never pointed at.** A picked PNG or JPEG (or a program's icon) is made 96 pixels at most and kept in the app's own folder; the key names it as `picture:` and 16 hex digits from its hash. Moving or deleting the original never breaks the key, and a deck or a phone can only name pictures this PC already made, never a file.
- **The `image` package** (MIT or Apache-2.0) does the reading and shrinking, with size limits set before it reads. It was already in the app through Slint, so no new package came in.
- **Phones get each picture once**, as its own `key_picture` message (a few KB), never inside the deck message. Until it arrives, or on an older phone app, the key shows its usual icon.
- **Shared decks don't carry pictures.** On another PC the key shows its usual icon.
- **An app key takes its program's icon** when it has no icon of its own; an icon the person picked is never replaced.

## 5 December 2026: app and game keys (module 75)

- **Open it** now brings an open app to the front instead of starting a second copy. Keys made before have no mode and work this way too.
- **An app key finds its window by the program's file name** (like `racer.exe`), read by Windows from the Start menu's shortcut when the app is picked, or the program file's own name. When neither is known, Bring it to the front and Open it then switch scene can't be saved: the key never guesses which window is the app's.
- **Open it, then switch scene** waits up to 60 seconds for the window and switches only once Windows lists it. Panic stops the wait; the scene then stays as it is.
- **The list of apps and games** is the Start menu's shortcuts, read on this PC when the editor opens; nothing is sent anywhere. No "played yesterday": that would mean reading Windows' usage history.

## 5 December 2026: Look and Effects finished (modules 73 and 74)

- **Hardware acceleration stays off**, shown as a locked row. The PC window keeps Slint's software renderer (the rebuild's rule): on the owner's low-end laptop the graphics card belongs to the game and OBS. Revisit only if a measurement says the window is slow.
- **Scene pictures on keys** ask OBS for a PPM picture 160 pixels wide (a format built into OBS's Qt), read by a few lines of our own (`pc/core/src/ppm.rs`): no image library added. One picture each time a scene goes on air, never a stream of them; off to start with; never on the mini deck.
- **Your own accent** is a hue between 175 and 335 degrees (never red, green or the warning's amber). The guard steps it darker until white words read at 4.5 to 1 on every fill and links at 7 to 1 on every look.
- **Phones take the accent and contrast** in the deck message (`look`), already through the guard; their background stays Midnight. On by default, since Violet is Midnight's own accent.

## 4 December 2026: Settings, templates and Panic's choices (modules 46, 65, 68)

- **Start with Windows** uses Windows' own per-user Run list through `reg.exe` (no admin, no new package), and starts the app with `--tray`: phones and Ctrl+Alt+P work at once, no window. Off to start with.
- **The update check** stays off until turned on. Once a day it asks `version.json` on the website with Windows' own `curl.exe`: one plain request, nothing about the person sent, nothing downloaded or installed by itself. Only a newer version shows.
- **Recording space** comes from OBS's own `GetStats` (`availableDiskSpace`), read every 30 s off air only. Under 2 GB (about half an hour of a 6000 kbps recording) the check names it; it never blocks going live.
- **What happened** is kept in a file on this PC, 7 days to start with (the design's default), with Until I quit and 1 day.
- **Panic's choices** run only Panic's own steps: a part Panic doesn't do in Settings is refused in words, never added. **Hold to end the stream** needs a 1.5 s hold, and the stream counts as ended only when OBS says so.
- **New deck** takes a name first; Only decks that work without OBS hides Streaming; Start empty is the Blank template.

## 4 December 2026: Work and Mic Guard's calls finished (modules 47, 50, 51, 57)

- **Push to talk** runs only while the key is held on the phone (`ptt` down and up); a plain tap does nothing, so the mic is never left on by mistake. If the phone's link drops while holding, the PC mutes the mic at once. The key says **Talking…** only once OBS says the mic is on.
- **Snippets fill in** `{date}`, `{time}` and `{day}` from the PC's clock as they type. **Window keys** press Windows' own shortcuts (snap left or right, full size, other screen, next or previous desktop); the arrow keys are sent as Windows' "extended" keys so Snap understands them.
- **The desk sign** changes from a **Set the desk sign** key, the tablet's Work panel, or the focus timer (**Desk sign follows focus**, off at first, on the phone): every Desk sign phone gets it, and the PC saves it. The focus timer never names anything but Focus and Free.
- **Mic Guard in a call** is Windows' mute only: with OBS closed and Teams or Zoom open (from the running programs' file names, read every 5 s only while Windows' mic is watched), the warning says "in your call", names the app, and Unmute unmutes Windows' mic. A call app's own mute button can't be read, so the board's "Works with Mute everywhere" is what we say.
- **Your voice right now** is the mic's level, sent about five times a second only while the talking alert shows, with a word (No sound, Quiet, Talking) so the bar is never the only sign.
- **A silent mic's Check again** waits for OBS to hear the mic (the PC clears the alert); after 10 s without sound it says Didn't work. Never a guess. **I'm quiet on purpose** holds that warning 5 minutes; talking while muted still warns.
- **The tablet's Work panel**: focus, the desk sign (through the PC), call keys (Teams, Zoom, Meet; Leave still held) and Snippets (the deck's Type text keys).

## 4 December 2026: Phones, Home and first run finished (modules 61, 62, 67)

- **First run follows the PC-Setup board**: Connect OBS Studio, Pair your phone, Pick a starting deck, Try it. The decks' offer (the first app's file) still comes before step 1. **Panic** is no longer a step of its own: its scene is picked in step 1 once OBS is connected (Settings › Panic as before); Panic is shown on Home and in the phone's tour.
- **Pick a starting deck** fills the empty first deck from a template (Streaming, Meetings, Work, Presenting, Editing; Blank left out), or adds one next to a deck that has keys. The board's Vertical deck isn't there: no vertical template yet (vertical keys are in the library).
- **Try it** says "It worked" only from this PC's own answer to the phone's tap (the `ack` carries `pressed`, the key's label), never a guess. It counts until first run is done.
- **Each phone says how it is** (`health`): battery and charging, Wi-Fi or cable, Android and app versions, its effects; on sign-in, when its effects change, and about once a minute. Only to its own PC over the encrypted link. **How fast it answers** is timed by the PC: a `ping` every 5 s while connected, the phone's `pong` back. A battery under **20%** and not charging warns on Phones.
- **Effects per phone** from the PC sends `effects`; the phone sets it as if picked in Look. **Identify** shows the phone's name for 3 s with a buzz.
- **Clock** and **Helper** are phone jobs: the stream's time from OBS with the show plan's part; Mic Guard and the mic as OBS says, with Panic. Both have Deck to go back.
- **Home's desk mic level** shows only while Home is open and Mic Guard is on (OBS's meters are already coming then), redrawn only when it moves a twentieth of the bar: light on old laptops.
- **Home's Last stream card**: the recap now keeps each scene OBS put on air (only when it changes), so the card draws the stream as a bar, scene by scene, with the marks, clips and catches as ticks. Each scene is named with its time, so the bar's colours are never the only way to tell.

## 4 December 2026: Sounds finished (modules 44 and 66)

- **Play both** uses a second OBS media source ("… sounds 2"), made the first time two sounds overlap. Off (the start), a new sound restarts the one source, which stops the first.
- A second tap on the same sound within **600 ms** is a double tap and plays once.
- **Trim** is where it starts (steps of 0.1 s or 1 s) and how long it plays (1, 2, 3, 5, 10, 15, 30, 60 s or the whole sound), not an end time: the app doesn't read the file, so it can't know its length before OBS plays it.
- **Fade in and out**: half a second each way, in five volume steps, into OBS only. An untrimmed sound fades out at the file's end as OBS reports its length once it plays.
- **Quieter music** lowers OBS's desktop sound (where music usually is) to 30% of its volume while a board sound plays, and puts back the exact volume OBS reported before, once both board sources stop. Not in Test mode or on the laptop's speakers. If the app closes mid-sound, the desktop sound stays low until set back in OBS: the stream itself is never touched.
- Groups are the person's own words: shown as typed on the phone, never translated. A sound kept off the phones still plays from the PC.
- The PC page starts as a **List**; **Pads** is a choice, kept in the sounds file.

## 4 December 2026: tiles and the notification while live (module 53)

- One controller for the whole Android app (`DeckApp`), so the window, the notification and the tiles share one link to the PC.
- **The link outlives the window only while live**: the notification starts once OBS says live (from the window, as Android 12 requires), keeps the link with the app closed, and ends when the PC says the stream is over, or on **Stop**. Off air, closing the app closes the link, as before. It's a foreground service of Android's connected device type (the PC on the home network).
- The notification says only what the PC confirmed: On air or Off air and the mic, Mic Guard's own words, or **Not connected** while the link is lost (it keeps trying). No sound. Its buttons: Mute or Unmute (OBS's mic), Save clip, Stop. **No Panic button**: Panic can't be a single tap there.
- Tiles: Panic (opens the app on its question; never hides the stream from the shade), Save clip, Mute everywhere (Windows' own mute), Focus (25 minutes) and Desk sign (In a meeting). The first three say **Not connected** without the PC and can't be tapped.
- A new phone message, `quick`, with two fixed names (`clip`, `mute_everywhere`) that the PC maps to built-in actions. The phone never names an action, so it still can't make a key that runs a program.
- With the app closed, only what the notification and tiles need runs: Preview's pictures, number keys and the phone's own chat reading stop until the window is back, so the laptop and the phone stay light while live.
- After **10 minutes** without the PC, the notification and its link give up, so a phone never keeps searching all night.
- Android 13 asks for notifications the first time you go live in the app, not at the first start.
- The home screen widget waits.

## 4 December 2026: this phone's own choices (modules 49 and 55)

- **Look › This phone** on the phone: Buzz when I tap, Lock to upright, Hide the phone's bars, Keep the screen on (While connected, the first choice and what the app always did; While live; Phone's setting) and Dim after a minute without a tap. Kept on the phone only, and kept when it unpairs.
- Dimming never happens over Mic Guard, Panic or the check, nor on a tally light or desk sign. The tap that wakes a dimmed screen never presses a key.
- The low battery line ("Phone battery 15%: plug it in") shows only while live, at 20% or less and not charging. It's the phone's own reading from Android; nothing goes to the PC.
- **Rename and Unpair from the phone**: two new phone messages, `rename_me` and `forget_me`, handled by the PC app's engine exactly as its Phones page would (each name used once; unpairing closes the link at once). The hub never sees them. The phone changes its shown name only once the PC says so.

## 4 December 2026: Routines (module 76)

- A routine is **When** plus **Then**. When: a time of day (every day, weekdays or weekends), a program opens, a program comes to the front, going live, the stream ending, a phone connecting, or only by hand. Then: the same steps a key can have.
- Steps run through the same runner as a key's steps: each waits for OBS, **Panic** stops a routine before its next step, and only one set of steps runs at a time. A routine due while another set runs doesn't start; Recent runs says so, rather than queueing it out of sight.
- The watcher is edge-triggered: its first look only records, so opening the app while live or with Zoom open runs nothing. A time fires once in its minute.
- **Not for streaming** routines wait while live and run once when the stream ends.
- Only program file names are read, never window titles. The list of open programs is read only when a routine needs it, every 2 seconds, to stay light on an old laptop.
- Routines are made on the PC only (they can open programs), kept in the settings file as `routines`, and never travel in a deck file. A routine that can't be read is left out, so it never stops the decks from loading.
- Recent runs keeps the last 20, in memory only, until the app quits.

## 4 December 2026: closing the window asks first (module 69)

- Closing the PC window asks **Keep running** (the tray keeps phones, Panic and Mic Guard working) or **Quit**, with **Remember my choice**. **Settings › Closing the window** changes the answer: Ask me, Keep running or Quit. The tray's own **Quit** never asks: it was chosen on purpose. OBS and the stream carry on either way.
- Saved as `onClose` ("tray" or "quit"; missing means ask) in the settings file.

## 4 December 2026: After the stream (module 70)

- **A mark while live is kept even when OBS can't add a chapter** (streaming without recording, or recording in a kind without chapters): the mark is the app's own, timed from OBS's live time, so stream-only users get YouTube chapters too. When OBS does record as Hybrid MP4, the mark also goes into the recording.
- **Clips count when OBS says it saved the replay** (its `ReplayBufferSaved` event), so a clip saved from OBS's own hotkey counts too.
- **The chapters follow YouTube's rules:** the first at 00:00 (an Intro is added, or a mark in the first 10 s moves there), a mark under 10 s after another is left out, and the page says so; under 3 chapters, it says YouTube needs more.
- **Kept on this PC only, 7 days**, one file per stream in the app's folder (`streams/`). OBS closing mid-stream ends nothing; only OBS saying the stream stopped does.
- **Copy uses Windows' clipboard** (a Windows part behind `Laptop::copy_text`). Make it a key and Next time come later.

## 4 December 2026: templates (module 65)

- **Six templates:** Streaming, Meetings, Work, Presenting, Editing, Blank. Built-in actions only: none runs a program, opens a website or types text.
- **No broken keys:** a scene key only for a scene OBS has (up to four), a mic key only for the mic OBS names; otherwise the key is left out. A test reads every template back as the app reads files.

## 4 December 2026: tray alerts (module 69)

- **Pop-ups by the clock are silent** (Windows' no-sound flag): a sound on this PC could go out on the stream, as Mic Guard's rule already says.
- **They show only while the window is closed.** Mic Guard always; a phone losing its link while live always (the design keeps both on while live); OBS stopping while live can be turned off in Settings.
- **The tray menu gains Undo**, beside Panic.

## 4 December 2026: version 0.48.0, keys with a long press and two taps (module 64)

- **A key can do something else on a long press or two taps.** Its own jobs, kept as `long_press` and `double_tap` in the deck file; the phone sends `slot` with the press and learns only their names. A slot the key doesn't have fails rather than running the tap.
- **Shift is one tap on the phone** (4 December 2026, module 58): a Shift chip shows above the keys when a key on the page has a Shift job; the next tap runs that job, then Shift turns off by itself. Kept as `shift` in the deck file; nothing you hold to use goes on Shift. A key with nothing on Shift does its tap.
- **A job for each phone, picked on the PC** (4 December 2026, module 67): Deck, Chat, Tally light (a scene from OBS's list) or Desk sign (the four signs). Kept in the PC's settings as `phoneJobs` by phone id, never in a deck file; removing a phone removes its job. Deck is kept as a job too, so a phone that was away when it was picked still goes back to its keys; a phone never given a job keeps what it picked itself. Chat needs a Twitch, YouTube or Kick name first. Chat opens or closes once when the job arrives; it can still be changed on the phone. Clock and Helper wait: the phone has no clock face yet, and Helper isn't designed in the repo.
- **Safety first:** a key you hold to use (Stop stream) has no long press, because holding is how it's used; nothing you hold to use can be two taps; folders have neither. Checked when the file is read and in the editor.
- **Only keys with two taps wait** (about 300 ms, Android's own double-tap time) to see whether a second tap comes; they dip at once so the tap still answers. Every other key is unchanged.
- **Pins on the bar do their tap only**, and only a tap turns a two-way key. Shift is a chip above the keys (module 58).

## 4 December 2026: version 0.47.0, the phone's bar from the PC, first run in four steps, icons and shortcuts

- **Pins are copies (module 49).** Pinning a key from the PC editor puts a copy with its own id on the phone's bar, at most two. Folders and keys you hold (Stop stream) are never pinned, on the PC or the phone: on the bar they would become one tap.
- **First run is four steps (module 61):** your decks, OBS (optional), Panic and its scene picked from OBS's own list, your phone. The six digits stay on Phones.
- **A key's icon is picked only from the built-in set (module 71).** Auto keeps the action's own icon. Your own pictures wait: a picture file is a new kind of data to check and send to phones.
- **Ctrl+Alt+U runs Undo from any app (module 68).** Each shortcut is asked of Windows on its own, so one held by another app doesn't take the other with it. Settings lists every shortcut.

## 4 December 2026: version 0.46.0, tablets, Test mode, the palette and PC effects

- **Three new phone messages.** `sound_test` (Test mode: board sounds go to the streamer's headphones only, set on every play through OBS's monitor type, kept in memory so a restart puts sounds back on stream), `transition` (only a transition OBS lists) and the silent mic's `mic_settings` (opens the mic's own settings window in OBS; nothing on the stream changes). Each is in the message table in `rebuild-architecture.md`.
- **Keys say what they're doing while they wait.** After 150 ms a pressed key says Switching…, Hiding… or Showing…; after 2 s with no answer from OBS it says Didn't work. The same timings as the base rules (module 40).
- **Tablets get a side panel at 900 dp and wider (module 50):** Chat or Work beside the keys, 300 dp wide, so six Medium keys still fit.
- **Break finds the break scene by name (module 52):** a scene called BRB, Break or Be right back. If none exists, there is no Break button, rather than a guess.
- **The PC gets its own countdown before going live (module 48)**, kept in the PC's settings (Off to start), separate from each phone's. Two or more safe problems give one Fix the safe ones button.
- **Ctrl+K works inside the window only (module 72).** With nothing typed, Enter does nothing, so a stray key can't run Panic. The app still registers only Ctrl+Alt+P and Ctrl+Alt+U with Windows.
- **Effects Auto on the PC (module 74) picks Light when Windows' animations are off or the PC has 4 GB of memory or less.** A threshold, not a speed claim; the owner's laptop check decides whether it moves.
- **Skip for now shows an example deck (module 42)** whose keys do nothing and say so. The phone keeps its screen on only while the deck is connected.
- **The download page shows each file's SHA-256 (module 80)**, taken from the files themselves when the page is built.

## 4 December 2026: version 0.45.0, keys with numbers, the plan, focus and small phones

- **Small keys are 72 dp wide, not 80 (module 59)**, so a 360-wide phone still fits four Small columns with the 10 dp gap. Heights keep the rules in CLAUDE.md (56 px at Small).
- **A new phone message, `scene` (module 52).** The show plan puts a part's scene on air. It runs the same `scene` action a key would, and only if OBS has that scene; the phone never sends anything that isn't a key the PC already allows.
- **Number keys (module 60) are three action types:** time live, dropped frames, sending speed. The phone asks for the numbers only while such a key is on screen, about every 2 s. Speed comes from OBS's own byte count across two looks at least 2 s apart; until there are two looks the key shows "– –". Off air the keys say Not live. Nothing is guessed.
- **Effects (module 55): Auto is light on a low-memory phone** (Android's low-RAM flag, or 128 MB or less for an app). The only motion is the press dip; Android's "remove animations" always wins.
- **Focus (module 57):** the ring ends with "Done?", with no buzz; a break ends silently. The plan's one-minute reminder does buzz, because it's chosen.
- **Still to come:** Break to the BRB scene, the desk sign following focus, Look's bar editor.

## 4 December 2026: version 0.44.0, the phone's pages

- **Preview pictures (module 45) only while the page is open**, about every 2 s, 320 pixels wide, to the phone that asked, never two asks at once (build guide: "one picture every 2 s only while open"). Their answers never toast. The state now carries `studio` and `scenes`, so Preview first shows On only once OBS says Studio Mode is on, even before OBS names the Preview scene.
- **Chat filters run on the phone (module 43):** Questions means a "?", Paid means Twitch Bits or a YouTube Super Chat (Kick sends neither in its public feed), Mentions means "@" and the deck's own channel names, as a whole name. Quiet stops the jump to the newest line rather than hiding chat. Pins and hidden lines are kept in memory only and clear when OBS says the stream ended.
- **Look's page order and text size (module 49) stay on that phone**, by deck; the PC and other phones aren't changed. One page always stays shown. The bar editor is still to come.
- **The tally light is always full screen when chosen (module 51)**, and says NO LINK, never Off air, when the PC is out of reach.

## 4 December 2026: version 0.43.0, the safety screens

- **Panic's sheet on the phone (module 46).** Each line ticks only from OBS's own answer to that step, never from the tap. Bring back puts back one thing and leaves the rest of Undo; Try again retries only what failed, in the scene that was on air before Panic, and keeps what already hid. A Panic that can't reach the PC closes the sheet at once: nothing was hidden.
- **Ask first is off by default** (build guide: "stays as a setting"). In a hurry one tap is safest. It's a switch in Settings › Panic and asks on phones only; Ctrl+Alt+P, the tray and the panel inside OBS never ask.
- **The check (module 48): Fix the safe ones** runs only fixes that can't put anything on air (unmute, start the replay buffer, turn on Mic Guard), together, and shows only when two or more apply: with one, its own button does the same.
- **The countdown has Off as well as 3, 5 and 10 s, and starts at 3 s.** The build guide names 3, 5 or 10; Off is for people who already counted down in their head. It runs on the phone alone and asks OBS only at zero, so Cancel never has to undo anything. On air shows only once OBS's state says the stream is live.
- **0.42.0 also carried Mic Guard's Unmute and Pause 10 minutes (module 47)**, merged while its release was being checked.

## 4 December 2026: version 0.42.0, the first app's features come back

- **Owner, 4 December 2026: "go ahead with all things … we want all in".** Everything in [remaining.md](remaining.md) is built in batches, each released to `main` when it is checked. This one brings back the first Python app's features that the decks still stored but never used.
- **The phone shows key colours and icons, and the bottom bar** (Mic from OBS, up to two pinned keys, Undo, Panic). The icons are one list, the same on the PC and the phone; a test keeps them equal.
- **Decks come up by themselves** again: a program in front (its file name only), going live (one live deck), working hours. Live wins over working hours. Set in Edit deck › Comes up by itself.
- **Decks in files and backups** in Settings: save the deck in use or every deck; adding a file shows what's in it and the keys to look at first (programs, websites, typing) before anything is added; a deck from a file never comes up by itself while live. Backups: one by itself each day (the last 7 kept), your own with Back up now, and Restore asks first and backs up the decks in use before it.
- **The PC editor makes keys with steps and folders**, finds a key (Ctrl+F) in every deck, page and folder, and runs a saved key with Try this key.
- **The help pages say only what the apps do.** What isn't back yet is marked "coming soon".
- **Next: the safety screens as their own release** (Panic sheet, Mic Guard's Unmute and Pause, the check's Fix the safe ones and countdown), one module at a time, because they touch Panic, Mic Guard and the messages.

## 3 December 2026: version 0.41.0, one app

- **Owner, 3 December 2026: "this is our main app".** Nothing says "new app" any more: not the installer, the Start menu, the app's words, the website or the docs. `docs/try-the-new-app.md` is now `docs/try-the-app.md`, `tests/test_new_apps.py` is `tests/test_apps.py`, the `new-apps.yml` checks are `apps.yml`.
- **The installer removes the first Python app** if this Windows user still has it, before it puts its own files in. Both made Start menu shortcuts with the same names, so the old uninstaller could otherwise take the PC app's shortcuts with it. The old deck file stays, so the decks can still come over. Earlier "(new app)" shortcuts are removed; an existing install keeps its folder.
- **Mic Guard with OBS closed works through Windows.** The PC app reads Windows' own mic level and mute, five times a second, only while OBS is closed and Mic Guard is on. Talking while Windows has the mic muted raises the same warning as in OBS. Opening OBS hands Mic Guard back to OBS. A number only; nothing is recorded.
- **Chat on the phone: YouTube and Kick join Twitch**, read from their public pages, no account. The channels are set in the PC app: Settings › Chat on your phone. Each line names its site. Chat goes from the site to the phone only.
- **Hindi on the phone:** Look › Language. Key, scene and deck names and chat stay the person's own words.

## 3 December 2026: version 0.40.0, the switch: the downloads are the new apps

- **Owner, 3 December 2026: "Go with full Rebuild".** The download website is now the Astro site (`site/`), and its buttons give the new PC app and the new phone app. The current Python app, the WebView Android app and the Python website are no longer built; their code leaves the repo in the next step (Git history keeps it).
- **The new phone app takes the current app's id** (`dev.projectcontrol.deck`) with the same test signing key, so it installs over the old Android app. It pairs again with the new PC app; the old pairing doesn't carry over.
- **The new PC app installs beside the old one** (its own folder and Start menu entry); uninstall the old one from Windows' Settings when done with it. Its decks were brought over on first start.
- **The files in "Latest test build"** are `<name>-setup-<version>.exe` and `<name>-android-<version>.apk`.
- **The owner's Studio** is built by the new site in the same encrypted format, at the same address, with the same passphrase.
- **The old code leaves the repo** (same day): the Python app, the WebView Android app, the Python website and the stage 1 scripts. The name and version move to `product.toml`, which every build reads; the Studio's page files move to `site/studio/`, the test signing key to `phone/`. `spikes/RESULTS.md` stays: it is the proof behind every number we quote. The Python tests that stay check the docs and what the apps share.
- **Mic Guard with OBS closed:** while OBS is open, OBS's mute counts; when OBS is closed, Windows' own mute counts. Wired in with 0.41.0.

## 3 December 2026: version 0.39.0, the phone app grows, and the sound board

- **The phone finds its PC again by fingerprint** (mDNS) when the router changes the PC's address, and pairs without the camera by the six digits.
- **Mic Guard's warnings buzz the phone**; the PC stays silent, as promised.
- **The check before going live is on the phone**, with its one-tap fixes; going live anyway stays the person's call.
- **The sound board keeps the current app's file format**, and the current app's sounds are copied over once, never moved. Phones only ever see a sound's name. Adding a sound uses Windows' own file picker (rfd, MIT).

## 3 December 2026: version 0.38.0, the new phone app pairs and shows the deck

- **The phone trusts one certificate**, its PC's, by fingerprint (OkHttp with a pinned trust manager); no certificate authority is involved.
- **Tested against the real PC link**, not a copy: a stand-in PC runs the Rust link and the phone's tests talk to it over real TLS. It found two real mismatches (which message names the PC; a second welcome), now fixed.
- **The pairing stays on the phone**, in the app's private storage with backup off.
- **The QR scanner is the current Android app's** (zxing), so it is known to work on Android 6.
- **The new phone app installs next to the current one** and comes in "Latest test build" as `<name>-new-app-android-<version>.apk`.

## 28 November 2026: the new PC app in "Latest test build"

- **Why:** the owner can only try the new PC app if it can be downloaded. Until the switch (R6) the website's own buttons keep pointing at the current app.
- **How:** builds.yml builds the new app's installer on every release from `main` and adds it to "Latest test build" as `<name>-new-app-setup-<version>.exe`. The website picks its files by exact name, so it never offers this one by mistake. Steps for the owner: `docs/try-the-app.md`.

## 28 November 2026: version 0.37.0, the new PC app's Windows parts

- **One crate holds every Windows call** (`pc/system`, deck-system), each `unsafe` with its reason; its rules are plain Rust tested on Linux, and its Windows calls are compiled for Windows before each push.
- **Ctrl+Alt+P is registered with Windows**, so only the app's own shortcut is ever reported; the keyboard is never watched.
- **Laptop keys copy the current app exactly**: its key names, its window-matching rule, its Alt tap before bringing an app to the front, its sound players.
- **On Windows the app lives in the tray**: closing the window hides it, so phones and Ctrl+Alt+P keep working. Quit is in the tray's menu.
- **Mic Guard and Windows' own mic level** are joined in a later Max step, once it's decided which mute counts during a call.

## 28 November 2026: GitHub checks only on the way to main

- **Why:** the repository is private, so GitHub's free plan gives it 2,000 build minutes a month (Windows minutes count double). Checking every push and every pull request used them up, and GitHub stopped running jobs.
- **Now:** the checks, the new apps' checks and the download builds run only on pull requests into `main`, and by hand ("Run workflow"). A push to `main` still builds the release for the website.
- **Work into `develop`** is checked on the computer that made it, with the commands in CLAUDE.md, before it is pushed.
- **Work goes to `main` in batches**, a few modules at a time, not after every module. This replaces "every change goes to main as soon as its checks pass" (20 November 2026) for as long as the repository is private.

## 28 November 2026: version 0.36.0, the new PC app's Settings with Mic Guard

- **Every change saves by itself**, on a copy of the settings checked as the deck file is. A change that fails says why and changes nothing.
- **What can never change is shown, not hidden:** keys show only what OBS confirms, the stream key stays in OBS, the encrypted link, phones can't add risky keys, no tracking, the keyboard never watched, no alert sounds on the PC. Each says Always or Never with a lock.
- **Panic's safe scene is cut to first**, before any mute, so the screen is hidden before anything else. Panic's other steps (made in the current app) are listed and can be removed.
- **Mic Guard's talking level is set with a live meter:** the mic's level shows only while Settings is open, ten times a second, as a number; nothing is recorded. The slider runs from -70 dB (quiet voice) to -10 dB (loud voice).
- **Start over** gives a fresh deck, forgets every phone and brings the first-run questions back; OBS and its settings are never touched. Remove all phones and Start over each ask first, in the page itself.
- **First run is its own module (R3i)**, after the Windows parts, so its steps can check the mic and the tray for real.

## 28 November 2026: version 0.35.0, the new PC app's Deck and key editor

- **The editor works on a copy.** Phones get nothing until Save; Save checks the deck exactly as the deck file is checked and names any problem by deck, page and key.
- **A new key starts from what it does:** Add a key opens the action library, and the key is named after the action. A key that does nothing is never made.
- **A key's light comes from OBS only:** a scene key says On air or Showing, a mute key Muted or On for the sources OBS reports on. Any other key says nothing rather than guess.
- **Clicking a key on the PC runs it, as a phone would**, through the hub, and only on the deck the phones show.
- **Folders, keys with several steps and two-way keys** show what they are; editing inside them comes next.
- **The key icons are the phone's own set**, generated from `icons.js` by `scripts/export_current_app.py`, so the two never differ.

## 28 November 2026: version 0.34.0, the new PC app's Phones screen

- **The QR code is dark on white**, though the window is dark: cameras read that best.
- **Matching numbers ask in a window of their own**, on any screen, saying why it matters: "Anyone on your Wi-Fi could be asking".
- **The PC announces itself on the home network** (mDNS, `_ctrldeck._tcp`) with its name, port and certificate fingerprint only. If the network doesn't allow it, the QR code still works.
- **Leaving the Phones screen puts the QR code away**, so a code is shown only while someone is pairing.

## 28 November 2026: version 0.33.0, the new PC app's Midnight look and Home

- **Panic stays on the PC's Home**, beside Go live, though the canvas's Home dropped it: Panic is always one tap away, phone or no phone.
- **No scene picture on the PC's Home.** It would ask OBS for a picture every 2 seconds on an old laptop; the scene's name and OBS's own figures say the same.
- **"What happened" lists only what the PC saw itself:** OBS coming and going, the stream and recording, Panic and Undo, Mic Guard, phones. A line never says which phone did something until the hub knows.
- **The window's type is IBM Plex**, cut down to Latin and embedded in the app (about 170 KB), so it looks the same on every PC.
- **The canvas's matching numbers replace its typed code** on the Phones screen (decided with the link, 0.30.0).

## 28 November 2026: version 0.32.0, the new PC app's engine

- **The PC window speaks to the hub as a phone does**, under the name "pc": Panic, Undo, a key tried from the PC and the check's fixes take exactly the same path as on a phone, and their answers come back to the window.
- **The check before going live moves into the new app now** (`precheck.rs`), not with the screens: it is part of the safety net, and the phone's Go live needs it.
- **Keys that act on the PC itself say "coming in the next update"** until the Windows parts are in (R3f), instead of pretending they worked.
- **R3 is split into eight modules**, R3a to R3h, like R2.

## 27 November 2026: version 0.31.0, the new PC app's hub

- **The phone's messages keep the current app's meaning** (press, Panic, Undo, levels, Mic Guard, decks), in the new link's words, so the new phone app's screens can follow the final designs without a new idea of what a key does.
- **Keys are pressed by their id, on a deck with an id**, never by their place: a phone with an old view can't press the wrong key.
- **Each phone message is handled on its own**, so a key in the middle of its steps never holds up Panic.

## 27 November 2026: version 0.30.0, the new link between phone and PC

- **TLS with the PC's own certificate, pinned by its fingerprint**, instead of signing each message: everything is private both ways, with tested, standard crypto (rustls with ring).
- **The QR code never holds the secret:** it carries a one-time ticket good for 5 minutes, and the secret comes over the encrypted link.
- **Matching numbers instead of a typed code:** the phone commits to its nonce first, so someone in the middle can't make the screens agree. No typing on the phone.
- **The pairing examples are worked out by Python from the written spec**, so Rust and Kotlin each answer to an implementation that isn't theirs.
- **R2 grows to six modules:** the hub (R2f) carries the deck, state and presses over the link.

## 27 November 2026: version 0.29.0, the new PC app's keys, Panic and Undo

- **The same answers as the current app, word for word**, from what OBS confirmed: twins of all its action tests.
- **The PC itself is one small interface** (`Laptop`) with a fake. The Windows version comes with the app's window (R3); the app never watches the keyboard, it only sends.
- **A key that runs its steps holds the line:** a second one waits its turn, and Panic stops it before its next step.

## 27 November 2026: version 0.28.0, the new PC app's live state and Mic Guard

- **The live state is a plain state machine:** the app hands it each OBS event and it says what changed. No task of its own, so the tests feed it events one by one and nothing depends on timing.
- **Mic Guard's rules are the current app's, number for number**, with twins of all its tests.
- **R2 is five modules now:** the actions with Panic and Undo (R2d) come before the encrypted link (R2e), because the link carries their answers.

## 27 November 2026: version 0.27.0, the new PC app's deck file

- **Today's shape, plus an id on every deck, page and key** (version 3), rather than a new shape: every deck the current app makes comes over as it is, and the two apps check a deck the same way, with the same words.
- **The new app keeps its own file**, `pc\deck.json` inside the current app's folder. It reads the current app's `settings.json` once and never writes to it, so both can be used side by side until the switch.
- **The list of actions is generated from the current app's** until the switch, and a test fails if they drift.

## 27 November 2026: version 0.26.0, the new PC app's OBS client

- **Our own small client, as in the Python app:** no OBS library, so nothing we don't understand runs against the streamer's OBS.
- **One stand-in OBS for the tests and for trying the app**, built into the PC app (it costs a few hundred kilobytes and is never used unless asked for).
- **The stand-in sends what real OBS sends**, including the events the Python stand-in skipped: the virtual camera turning on or off, a recording paused or resumed, a replay saved. "Never guess" can only be tested against news that arrives the way OBS sends it.

## 27 November 2026: version 0.25.0, the rebuild on the new stack starts

- **The owner's call: a new stack, from scratch, with a free hand on the architecture.**
  - The PC app in Rust with Slint, the phone app in Kotlin with Compose Multiplatform, the website in TypeScript with Astro.
  - The plan is [rebuild.md](rebuild.md); how the new apps work is [rebuild-architecture.md](rebuild-architecture.md).
- **Side by side until the switch.** The current app stays on the download page until the new apps do everything it does (step R6).
- **A new, encrypted link replaces today's.**
  - TLS both ways, and the phone trusts only its own PC's certificate.
  - Pairing by a one-time QR ticket, or by matching numbers on both screens; the secret never sits in the QR code.
  - The phone signs in by signing a fresh challenge (HMAC-SHA256).
  - Why: today's link can be read by anyone on the Wi-Fi, and the PC's messages to the phone aren't signed.
- **Decks carry over; phones pair again once.** The new PC app reads the current settings file once, without changing it.
- **Every key gets its own id**, not a position, so moving keys never breaks Undo, the favourites or a phone's view.
- **Slint under its Royalty-free 2.0 licence:** the Slint badge on the download page (section 2(b)). Until 5 December 2026 the About screen showed AboutSlint too; the owner asked for it on the website only.
- **The phone app is built for Android 17 and runs on Android 6 and newer.** The Compose libraries need Android 17 to build.
- **Tools and libraries are pinned**, and a new version is taken only when it is at least two weeks old.

## 27 November 2026: version 0.24.0, the phone's Deck in the final design

- **The live strip says only what the PC sends today.**
  - It shows the time on air, or the scene off air; the mic, on or muted; the vertical stream; Rec.
  - The canvas's "No dropped frames" and "5 of 6 ready" wait until the PC sends them (Home, module 48). Saying nothing beats guessing.
- **Showing stays green, as the build guide says**, though the canvas draws it violet. Red is on air, green is on.
- **Levels use OBS's own fader scale** (96 dB range, 6 dB offset, as in libobs), so the phone's slider sits where OBS's does. 100 is 0 dB; the middle is about -19 dB.
- **The phone can only move the mic and Desktop Audio.** The new `level` message names `mic` or `desktop`, never a source, so a phone can't reach anything else.
- **On a small phone (360 wide, or under 700 tall), Levels move into a sheet** behind a button at the top. The keys keep the room.
- **No link:**
  - Levels go, and the bar's Mic just says Mic: nothing there is confirmed any more.
  - A tap on Panic says nothing was hidden, and names Ctrl+Alt+P on the laptop. Panic itself is redone in module 46.
- **The website's phone pictures are now 390 × 844**, the design size. The owner's 360-wide phone gets the small layout.

## 27 November 2026: version 0.23.1, the stand-in OBS learns the final pass

- **It follows obs-websocket, not our hopes:**
  - Turning Studio Mode on puts the program scene in the preview.
  - Setting a preview scene without Studio Mode is refused (506).
  - Putting the preview on air swaps the two scenes, as OBS does by default.
  - Every change sends its event, so the app's "never guess" can be tested.
- **Going live says "starting" first, then "started"**; `go_live_seconds` holds it at "starting", so tests can check that On air waits for OBS.
- **It hands out a stream key with the service, as OBS does,** so tests can prove the app takes it out before anything leaves the PC.
- **Pictures stay PNG:** the tests only need an image, and a JPEG would need an image library.
- **A test keeps the build guide's list of OBS requests and the stand-in in step:** a request named there and unknown to the stand-in fails the build.

## 27 November 2026: version 0.23.0, how a key shows a tap

- **One small file decides** (`ui/phone/keys.js`): "Switching…", or the key's own word ("Unmuting…", "Hiding…", "Going live…"), after 150 ms with no answer; "Didn't work" 2 s later, with a message saying why; then back to what OBS last confirmed after 3 s. The page only draws. Node tests check every timer with a fake clock.
- **The laptop gives OBS 2 s too**, so its own reason ("OBS didn't answer in time") usually arrives first. The phone's 2.15 s covers a laptop that doesn't answer at all.
- **A late "yes" after Didn't work is believed** at once: OBS did it, so the key shows it. A late "no" changes nothing.
- **"Still trying…" stays only for taps that aren't keys:** the bar's Mic, Undo and Panic, the check's buttons, choosing a deck. Panic (module 46) and Mic Guard (module 47) redo theirs.
- **A dropped link:** every key that needs the PC turns dashed, says Waiting for PC and can't be tapped until the PC sends the deck again. Folders still open. If taps were in flight, a message says the laptop was lost, because they may or may not have happened.
- **A second tap on a waiting key takes over**, and the key keeps saying what it's doing, without a flicker.

## 27 November 2026: version 0.22.0, Midnight colours in the app

- **Midnight is the default look** on the phone, the laptop window, the panel inside OBS and the website. The default theme is still stored as `dark`, so nobody's choice breaks; its name on screen is **Midnight**.
- **Theme names:** the old navy theme (stored as `midnight`) is now called **Navy**; **Graphite** (stored as `graphite`) is the old default grey and blue. Navy, Forest and Sunset keep their blue buttons.
- **Two old contrast failures fixed:** Light's green words were 4.2:1 on white (now #1F7A4D, 5.3:1); Neon Coast's pink buttons had 3.3:1 white words (now #D6246F, 4.8:1). A test now checks every theme.
- **A scene viewers see says On air in red while that stream is live**, and Showing in green off air. The phone, the laptop's Deck page and the panel follow it.
- **Switches say On or Off in words**, on the phone and the laptop. On is violet now, not green: a switch is a control, and green means a confirmed state.
- **A muted mic on the bar is soft red;** only Panic is solid red, so the two never look alike.
- **Key edges** use #635E7A where they must stay visible (3.2:1), not the canvas's #4E4964 (2.3:1).

## 27 November 2026: the final designs, and how we build them

- **The final designs** are in the design canvas (https://claude.ai/artifact/8XmHUcAbs4sEJhwgt5X4C7) and copied into [design/build-guide.md](design/build-guide.md). Code follows the build guide; if the two disagree, the build guide wins and the canvas gets fixed.
- **Midnight colours** (owner: the old colours were "too much normal"): ink surfaces with a violet undertone, one vivid violet for actions and safety, brighter lights, candy key colours, and a brand gradient for brand moments only. **Graphite** stays as a theme with the old grey and blue.
- **Red means live, on air and muted; green means on** (from the version 2 designs; the code still lights live keys green until module 38 and 41 change it).
- **Panic is one tap by default:** it hides at once, then the sheet ticks each step as OBS confirms it, with Bring back for one item and Undo for all. **Ask first** stays as a setting.
- **Mic Guard:** "Don't warn me again" becomes **Pause for 10 minutes**, which turns itself back on. **Keep muted** (I meant it) asks again after 5 minutes of talking. The laptop stays silent: the canvas's "Play a sound on this PC" switch is dropped, because OBS could broadcast it (brand.md).
- **Scene pictures on Preview:** every 2 seconds, only while the Preview page is open (the old plan said every 10 s).
- **The bar:** up to 4 pinned keys plus Panic (was 2), Panic at the end each phone chooses.
- **Chat stays read only.** Pin and hide work on that phone only and clear after the stream.
- **New rules:** the stream key never leaves the PC (phones see the service name only); the desk sign never shows meeting names; Test mode always shows a banner; Hindi uses the phone's own font.
- **How we build:** one module per screen, 38 to 82 in [modules.md](modules.md), base first (38 to 41). Until 5 December 2026 every reply ended with **Next: Max** or **Next: Normal** (owner, 27 November 2026); the owner dropped it then.

## 22 November 2026: version 0.21.0, feedback that looks the part, bulk edit, a new theme

- **The phone's own bars (Android app):** the app hid the status bar (clock) and navigation buttons by itself and left their space empty. Now they show, coloured to match, and **Look › Full screen** hides them on purpose (saved in the app). In a browser the switch shows greyed out: only the app can do it.
- **Look › Bottom bar › Hidden:** this phone shows no bottom bar (Mic, Undo and Panic go with it), for a second phone that only shows chat. The laptop's per-deck bar setting stays as it was.
- **Key editor:** **Save key** is the last button, blue, with a tick; the top button says **Save deck**, so the two saves can't be mixed up. Save key says what's next ("Press Save deck to send it to your phone").
- **Feedback rules** (docs/design/system.md › Feedback): toasts by type (success, error, warning, info) with an icon and a coloured edge; the app's own dialogs replace every browser confirm and prompt box (titles that ask, the action named, red for delete). Tests answer the dialogs with a small helper.
- **Bulk edit:** in Edit deck, **Select keys**, then colour, move to another page or delete them together.
- **More editing keys:** DaVinci Resolve (blade, selection, snapping, zoom to fit, full-screen viewer, go to start, redo), Premiere Pro (razor, selection, ripple delete, snapping, zoom to sequence, render, redo), CapCut (marker, delete, export), Photoshop (eraser, crop, free transform, new layer, deselect, save as), and Audacity (record, play, split, undo, redo, export), each its app's default shortcut. New key names: backslash, slash, semicolon, brackets.
- **Neon Coast theme:** pink and orange sunset over deep teal, cyan links. Asked for as a "GTA 6" theme; the name and look of that game belong to Rockstar, so the theme only shares the mood.
- **Settings:** every setting a row (name left, control right on a wide window), the card's buttons last, on the right, under a line; even spacing between groups.

## 22 November 2026: version 0.20.0, YouTube chat that works, a calmer Deck page

- **YouTube chat stuck on "reconnecting":** tested against real YouTube streams this time. The app sent a bare browser name ("Mozilla/5.0"), and YouTube answers that with a near-empty page, so no chat was found. It now sends a full browser name (read 14 to 100 messages in 25 seconds from five live streams). It also follows the computer's proxy settings. The channel's Live tab now has a newer layout ("contentId" with a LIVE badge); both are read. **Every live stream on the channel is read** (up to 3), so a main and a vertical stream show together. "Chat is disabled for this live stream" now shows as **YouTube: chat is turned off for this stream**, instead of "reconnecting".
- **Clicking a key on the Deck page runs it** (owner: "nothing happened"), the same as a tap on the phone; while editing, a click opens the key.
- **Deck page, calmer:** using the deck shows the decks, the keys and **Pages on the phone**; Find a key, page tools, the bottom bar and Panic show while editing. Rename and Remove for a deck are icon buttons.
- **Pages on the phone (owner: "where do Sounds and Chat come from? can't move or remove them"):** each deck keeps where Sounds and Chat sit among its pages (`tabOrder`, with `page` standing for the deck's next page) and which it hides (`hideTabs`). The phone marks them with their icons. A phone whose job is only Chat or only Sounds still shows that page.
- **Icons for simple buttons:** Rename (pencil) and Remove/Delete (bin) are icon buttons with a tooltip and a spoken name; buttons whose meaning needs words (Restore, Unpin, Add page, Delete key) keep their words, with an icon in front. Removing a phone now asks first.
- **Sounds page:** smaller tiles: play, name, rename and delete on one row, the volume under them.

## 22 November 2026: version 0.19.0, owner's test notes

- **Backups (owner: "it takes backups multiple times"):** one automatic backup, replaced as you work (still at most every half hour, so it holds the decks from before the latest round of changes), and the owner's own with **Back up now**, kept until deleted (up to 50). **Delete** on each. Restore makes the decks in use the automatic backup, so it can be undone. The old ten copies become one: the newest is kept.
- **A sound replayed when OBS started:** OBS plays a media source's file whenever it loads it. The app now empties its sound source when OBS says the sound ended (unless a newer tap is playing), when Stop is pressed, and when it connects to OBS. The app now asks OBS for media events.
- **YouTube chat during a vertical stream:** the app found streams only on the channel's `/live` page, which may not show a vertical (Shorts) stream, and looked once a minute. It now also reads the channel's Live tab (`/streams`) for any stream marked live, looks the moment OBS goes live (main or vertical), then every 15 seconds until it finds it.

## 22 November 2026: version 0.18.0, a fresh-eyes audit and a livelier website

- **Showing, not On air:** a scene key said "On air" while the top said "Off air". The scene viewers see now is **Showing**; "live" and "off air" mean streaming only.
- **OBS's password in the window:** typed on Check connection, kept in `obs-password.txt` next to the app's other files on the laptop (OBS keeps the same password in its own file). Tried after OBS's own, so a stale one never locks OBS out. Never in Copy details or deck exports. No more command-line flags in fixes.
- **Wi-Fi changes:** the app looks for a new home-network address every 30 seconds and listens there too; the QR code follows.
- **Dropped Wi-Fi:** the laptop sends each phone a small `tick` every 10 seconds; 25 seconds of silence and the phone closes the link, dims its keys and reconnects.
- **Few keys, bigger keys:** at Medium size, a page with 4 keys or fewer shows them two across and taller; 5 or 6 are taller.
- **Website (owner, 22 Nov: "looks very basic, people can't be convinced"):** How it works and Features rebuilt as illustrated cards in one hand-drawn line style; Owner, same day: "overdone, and sharp corners". So: rounded corners in every drawing and website icon, matching the rest of the design; thinner, softer lines; no draw-in animation; doodles only in How it works and Features. "Set up in a minute" became "Three steps": a time we haven't measured.
- **Not done yet:** a live mic level on the Mic Guard page (needs levels sent to the window), and the other ideas in the audit list.

## 22 November 2026: version 0.17.0, legal pages and every screen size

- **Privacy policy, terms of use and open-source licences** are on the website (`/privacy.html`, `/terms.html`, `/licenses.html`), written in plain words from `website/legal/*.md`. They say what the app really does: no account, no tracking, chat read from the platforms only when set up, update checks off unless turned on. Terms follow the laws of India. Linked from the website footer, the Docs footer and the laptop app's About.
- **Contact address:** never in the code. The build reads `CONTACT_EMAIL` from Netlify; until it is set the pages say one will be added. With it, the build also writes `/.well-known/security.txt`.
- **Not legal advice:** a lawyer reads them before anything is sold (stage 6). Listed in `docs/legal-checklist.md`.
- **Screen sizes checked** at 320, 375, 768, 1024, 1366, 1920 and 2560 wide, in a real browser, for sideways scrolling and items off the edge. Fixed: the install guide's footer at 320 px; the website name wrapping on small phones; links under 44 px on touch screens; tablets now get bigger keys instead of empty space; the laptop app uses more width on very wide screens; tables in the Docs scroll on phones.

## 22 November 2026: version 0.16.2, one alignment, and a bug and security audit

- **Continuity:** Small keys centred their words while every other key, sound and tile is left-aligned; now every tile is left-aligned, icon above the words, at every size (owner).
- **Every tap and click gets an answer:** a bug while handling a phone message used to leave the phone on "Still trying…" forever; it now answers "That didn't work. Try again." and the link stays up. A bug behind the laptop window now answers in words (`ok: false`), never silence, and the window's buttons handle a lost app or a strange answer instead of doing nothing; the QR, the 6-digit code and Check connection check the answer before using it.
- **Nothing on disk can stop the app starting:** a damaged or unknown paired-phones file is kept aside (never deleted) and the app starts with no paired phones (they pair again: the safe way round); one broken phone entry is skipped. A damaged laptop key file gets a new key.
- **Floods:** at most 24 phone links at once (more are turned away with 503, real phones still join); the messages waiting for one phone are capped at 1000, so a phone that stops reading can't grow the laptop's memory.
- **Hostile input, tested:** every phone message type and every laptop window action is sent odd values (empty, huge, wrong types, paths, markup): always an answer, never a crash, and no deck invented or renamed. The QR picture is placed on the page only if it is an SVG.
- **Checked and already right:** the server answers only its own addresses (no DNS rebinding), checks the Origin and a secret key compared in constant time, Setup opens on the laptop only, every phone message is signed, numbered, size- and rate-limited, the pairing secret leaves the address bar, names are placed as text (no HTML) everywhere, file names never come from a request, only three website pages can be opened, and the Android app loads only the paired laptop's pages, has no file access, and opens YouTube links only.

## 22 November 2026: version 0.16.1, a screen-by-screen polish pass

Every screen captured and checked (phone: pairing, deck, decks, Look, Sounds, Chat, light theme, List, Small with bigger text, on its side, live and muted; laptop: every page, Add a deck, Switch by itself, Settings to the bottom, light theme, a narrow window; website: home, install guide, docs on a laptop and a phone). Fixed:

- **Phone:** Small keys with bigger text cut "Gameplay" and showed "On air" too big; "Everything" was cramped (now **All**); the sound board's Stop key had a blank-box icon (now a stop sign); the pairing page has the logo.
- **Laptop:** Check connection used text marks (✔ ✘) instead of the app's line icons; tick boxes were tiny browser defaults (now 20 px in the accent colour, and a chosen program is highlighted); in a narrow window the version text sat squeezed beside the logo; Home was tinted green even off air (green now means live only); About now links to the website, the docs and the privacy page (only those three addresses can be opened).
- **Website:** on a phone the docs list pushed every page's words far down (now **All docs pages** folds away, and opens when you search); docs cards said only "Use it" (each now says what the page is about); Docs stays in the phone's top bar.

## 22 November 2026: version 0.16.0, the website on the same design system

- **Same look as the app:** the website loads `design.css` (copied by the build) and its own `site.css` is rewritten on the tokens, without the layers left by earlier redesigns.
- **Real phones:** every phone picture sits in a device frame with a status bar, camera dot and home bar, so nothing of the screenshot is cut by rounded corners.
- **A carousel** of ten real phone screens (swipe, buttons, arrow keys, dots), each with a line on why it helps.
- **What, how, who and why trust it:** what it is (control, safety, your audience); how it works (3 steps); features grouped by the job they do, each with why it helps; who it's for (new streamers, older laptops, calls and work, editors); why trust a new name: six plain facts the app keeps to (no account or trackers, your things stay home, never in the stream's path, never guesses, signed taps, only measured numbers), and the early-build status said out loud. No testimonials or numbers that weren't measured.

## 22 November 2026: version 0.15.0, one design system for the phone and the laptop

- **Owner:** the UI felt random and "common": different buttons, tiles, popups and colours from screen to screen, no safe areas, settings in no order, no loading states; follow real guidelines (Apple's, the laws of UX). Hindi stays as it is until launch.
- **[design/system.md](design/system.md)** is the rulebook: principles from Apple's Human Interface Guidelines (clarity, consistency, safe areas, 44 pt targets, grouped lists) and the Laws of UX (Fitts, Hick, Miller, Jakob, Doherty 400 ms, von Restorff, aesthetic-usability, Tesler, peak-end); tokens; components; patterns.
- **`ui/phone/design.css`**, served at `/design.css` to the phone page, the laptop window, the Setup page and the OBS panel: semantic tokens (surfaces, lines, text, accent, ok/danger/warn, space, radius, type, shadows, motion), the five themes as token sets only (no rule per component any more), high contrast, and shared components: button, tile/card, segmented control, toggle, grouped list, sheet, toast, badge, field, skeleton, empty state.
- **Phone:** rebuilt on the tokens; every edge in the safe area (status bar, notch, rounded corners, home indicator, and the side bar when turned); loading shapes until the laptop answers; Look in three groups (Keys, Theme, This phone) with theme previews and toggles for on/off settings; one button style everywhere; pairing steps numbered.
- **Laptop:** rebuilt on the same tokens (about a hundred hard-coded colours gone, so every theme works everywhere); loading shapes; Settings regrouped by use (Streaming, Your decks, You and look, App, Start over) with an index on the side; on/off settings are toggles; theme previews like the phone's.

## 21 November 2026: version 0.14.1, no Audio page; plain volume sliders

- **The phone's Audio page is gone** (owner: no audio controls in the app). OBS's volumes stay in OBS. The Volume up/down keys stay as keys. `core/mixer.py` and its messages were removed.
- **Sounds volumes are a plain slider** that snaps in steps of 5, with the number beside it: no −5/+5 buttons (owner).

## 21 November 2026: version 0.14.0, the phone page in Hindi

- **Look › Language:** English or हिन्दी, per phone. `ui/phone/lang.js` holds the Hindi words; it swaps the page's English words as they appear (a MutationObserver), so `app.js` stays in English and a new word needs only a new line there. `<html lang>` follows.
- **Never changed:** key names, scene names, source names and chat: the person's and viewers' own words.
- Words kept as they are: OBS, YouTube, Twitch, Kick, Mic Guard (names). Hindi words chosen for short, everyday UI; the owner should read them and say what sounds wrong.
- **Next for languages:** the laptop window and the website stay in English for now; more languages are a new block of words in `lang.js`.

## 21 November 2026: version 0.13.0, two phones, two jobs, Kick chat

- **Look › This phone shows:** Everything, Keys, Chat or Sounds, per phone (kept on the phone). Keys includes folders. The bottom bar (Mic, Undo, Panic) stays on every phone whatever its job: safety is never hidden.
- A job with nothing to show (Chat with no chat set up, Sounds with no sounds) shows everything, so a phone is never blank.
- **Kick chat** (same version): the laptop reads the channel's chat room id from Kick's public channel page (`kick.com/api/v2/channels/<name>`) and subscribes to Kick's public chat feed (Pusher), the same one the website uses, with no account; emotes become `:name:`; lines start with **KK** when more than one chat is on. Unofficial: Kick's site can turn such readers away (Cloudflare); the phone then says "Kick: can't connect" and the laptop keeps trying, slowly.

## 21 November 2026: version 0.12.0, scene pictures, off unless chosen

- **Off by default**, for low-end laptops and phones (owner: "low effort for pc and mobile"). **Look › Scene pictures on scene keys › On**, per phone.
- **Only while asked for:** a phone with pictures on asks when it opens and every 30 s while its screen is on; when no phone has asked for 45 s, the laptop stops. Off sends "no more" at once.
- **Light:** OBS makes one 192 × 108 JPEG at quality 40 every 1.5 s (`GetSourceScreenshot`), the deck's scenes in turn with the scene on air every other time; at most 24 scenes. Never in the stream's path: OBS reads its own picture, nothing is added to a scene.
- **Safe:** only `data:image/jpeg` or `png`, under 60 KB, is sent; the phone checks the same before showing it.

## 21 November 2026: version 0.11.0, "A new version is out", only if turned on

- **Settings › Updates**, off by default (rule: no telemetry; nothing reaches the internet unless the person sets it up). When on, the app asks the download website for `version.json` at start and every 6 hours, with a plain client name and nothing about the person or laptop. Home shows "Version N is out" with **Get it**, which opens the website. Nothing downloads or installs by itself.
- The website build writes `version.json` (its version and build number).

## 21 November 2026: version 0.10.0, the Audio page (removed in 0.14.1)

- **Volume sliders on the phone:** an **Audio** page after the keys while OBS is open: every OBS source with sound (not cameras or pictures, not the app's own sound board source), 12 at most, with a slider, **On/Muted**, and OBS's number in dB.
- **Never guess:** the list and the numbers come from OBS (read at start, then OBS's events). A slider sends at most every 150 ms; the number changes when OBS says so.
- **Never a boost:** the slider runs from silence to 0 dB, the source's own level. Its scale: 0 is silent, 1 to 100 is −60 dB to 0 dB.
- **Light:** each slider step's answer needs no buzz or message; **Look › Audio page › Hide** removes the page for a quieter old phone.
- **Bug found on the way:** a page coming or going (Audio, Chat) rebuilt the keys without their OBS state until the next change; they now redraw at once.

## 21 November 2026: version 0.9.0, deck backups, find a key

- **Backups:** before the settings are saved, the file as it was is copied to the `backups` folder, at most every half hour (one copy for a run of edits), plus one at start; the last 10 are kept, and an unchanged file isn't copied twice. Settings › Backups lists them (when, decks, keys) with **Restore**; the deck in use is backed up first, so a Restore can be undone. Only files of ours, by name, can be restored.
- **Find a key:** a search box on the Deck page looks through every page and folder of the deck (name, scene, app, what the key does) and jumps to the key, lit up for a moment.

## 21 November 2026: version 0.8.0, master volume, the add box, chat in bundles

- **The add box:** the whole-page drop frame was replaced by a box at the end of the sounds grid, as the owner asked: **Add sounds** (click to pick, or drop files on it). While files are dragged it says **Drop to add** and lights up.
- **Volumes:** a master volume (**All sounds**) and every sound's own volume, both in steps of 5 with the number (the −5/+5 buttons were removed in 0.14.1). A sound plays at its own volume times the master (kept in sounds.json). A master change reaches a sound already playing in OBS.
- **OBS's own slider for the sound source** is set on every play, so it can't be the volume control; the page says to use the app's. Asked by the owner: they saw the OBS slider jump when a sound played.
- **Chat in a raid:** the laptop sends new messages to the phones in bundles, at most twice a second and at most 50 a bundle (the newest; a phone opening chat later still gets the last 100). The phone adds a bundle of more than 5 without the slide-in, and jumps to the end. Normal chat keeps its gentle animation (owner: "basic animation is okay").

## 21 November 2026: version 0.7.2, YouTube chat read by the laptop

- **The YouTube chat box didn't work:** on the owner's phone it showed "net::ERR_BLOCKED_BY_RESPONSE". YouTube only lets its chat box sit inside pages on real websites, and the deck is on a home-network address (192.168…). That can't be fixed from our side.
- **OBS doesn't help:** OBS can show chat in a dock or an overlay, but obs-websocket gives no way to read it.
- **Now:** the laptop reads the stream's public chat page (the "Live chat" view, every message), as a browser does, with no account and no key, and sends each message to the phones as plain text, in the same list as Twitch. With both, each line starts with YT or TW (a word, not a colour). Super Chats show with their amount. It is unofficial: if YouTube changes its page it can stop until an update; **Open in YouTube** stays. The phone page no longer allows frames (`frame-src` removed).

## 21 November 2026: version 0.7.1, downloads always published

- **Downloads broke after 0.7.0:** GitHub left the new test build as a hidden draft (no tag), so the website found no release and its downloads stopped. The release step now waits after removing the old build, checks the new one is published, publishes it if not, and fails the run if it still isn't. The website build waits out a missing release (GitHub swapping old for new) for up to 10 minutes instead of failing at once.

## 21 November 2026: version 0.7.0, sound board, icons-only bar, installable website

- **Sound board:** the laptop's new Sounds page adds (pick or drop files: MP3, WAV, OGG, M4A, FLAC, 15 MB each, 60 at most), renames, sets the volume of, reorders and deletes the person's own sounds. They stay in the sounds folder next to the settings; phones get names only, never a file or a path. The phone gets a Sounds page to swipe to, with Stop.
- **Into OBS, not desktop capture:** one media source named after the app goes into the scene on air the first time a sound plays there, set to "monitor and output", so viewers hear it and so does the streamer. No plugin, no virtual audio cable. Without OBS, or by choice (Sounds › Where sounds play), it plays on the laptop's speakers. Nothing is bundled: no meme or copyrighted sounds.
- **Icons-only bottom bar:** Look › Bottom bar › Icons hides the words on Mic, Clip, Undo and Panic for a cleaner screen; each still has its name for screen readers.
- **Installable website and home-screen phone page:** the website has a manifest and a small service worker (pages work offline; downloads and the Studio are never cached). The phone page has a manifest so "Add to home screen" opens it full screen; it is served over plain http on the home network, so it gets no service worker.

## 21 November 2026: version 0.6.0, chat as a page, bottom bar per deck, themes, You

- **Chat as a page:** the chat button is gone; Chat is the last page to swipe to (after Main, Vertical…), with a count of new messages on its tab. YouTube chat now shows inside the page: with a channel, the laptop looks at the channel's public live page every minute (no account, no key) and finds the stream's id; the page shows YouTube's own chat for it (`frame-src https://www.youtube.com` on the phone page). With Twitch and YouTube both, **Twitch | YouTube** switches.
- **Discord, Teams, Zoom states:** asked to show muted or not. They don't tell other programs, so the keys can't know; showing a state would be guessing (rule: never guess). The docs say why and suggest a two-way key.
- **Bottom bar:** per deck `showBar` (Automatic, Always show, Hide). Automatic: shown on decks with OBS keys or pinned keys, so Discord and work decks get the whole screen. The Gaming template hides it, keeps Clip as a key, and gets a **Cam** key for OBS's camera when added with OBS open. Pinned keys swap by dragging one onto the other.
- **Themes:** Dark, Light, Midnight, Neon Sunset and Forest, on each phone (Look) and the laptop (Settings › You, kept in the window). Green on, red muted and yellow warning keep their meaning in every theme. "Neon Sunset" is a sunset neon look; another game's name isn't used.
- **You:** `me` (name, colour) in the settings file. The laptop greets by time of day and shows a chip in the sidebar; the phone's round button shows the initials in the colour, and the sheet says "Hi, Sanket".

## 21 November 2026: version 0.5.5, an audit of every screen

- **How:** a real browser opened every page of the laptop app (1366, 900 and 760 wide, the editor open), the phone page (320×640 to 800×1280, landscape, every key size), the OBS panel, and every website and Docs page (360, 768, 1280 wide), looking for errors, broken pictures and anything wider than the screen.
- **Found and fixed:** the phone's scene line ran 8 px past the right edge on phones up to 420 px wide; the website's "A deck for every job" section made the page scroll sideways on phones. Everything else was clean.
- **Cleared:** the first design canvas's 16 pictures (1.4 MB, still saying "Deckhand"; the real screens replaced them); about 5 KB of style rules nothing used any more (website and laptop app).
- **Added:** link previews (title, words and picture) when the website is shared on WhatsApp, Discord or X; "No extra hardware" with the other promises; more real screens in the Studio; a brainstorm of ten next ideas on "Where we are".

## 21 November 2026: version 0.5.4, a balanced website: line icons and doodles

- **Asked:** the emoji version was hard to read and lost the professional look; use doodles and drawings, balanced, good enough to sell later.
- **Decided:** no emoji. Line icons in the app's own style and colours (green for safety and trust, red for Panic and Mic Guard, blue for the rest); hand-drawn style drawings for the three steps (a laptop with a tick, a phone scanning, a finger tapping a key) with dashed doodle arrows; a hand-drawn green underline under "control deck". Features are cards again, each an icon tile, a title and one short line; phone pictures have a title and a line. The lead is one clear sentence again.

## 21 November 2026: version 0.5.3, the Studio opens with "mango"

- **Asked:** no Netlify setup for now: use "mango" as the Studio's passphrase.
- **Decided:** the website build uses "mango" when Netlify has no `OWNER_PASSPHRASE`; one set on Netlify wins. The owner was told plainly: one short word is easy to guess, and the encrypted Studio file is on the public site, so the plans inside are only lightly protected until a longer passphrase is set.

## 21 November 2026: version 0.5.2, a simpler website, "Where we are" in the Studio

- **Website:** fewer words, more pictures: emoji badges under the download buttons, the three steps as big icons, the decks as emoji chips beside two phones, features as a grid of icons with two or three words each, phone pictures with one-line captions, five quick answers instead of ten. The two phones side by side keep their own heights (the first had an empty, stretched frame).
- **Studio:** a first page, "Where we are" (`docs/status.md`): progress, what's left, ideas for later, where to look. Kept up to date with every release (CLAUDE.md).

## 21 November 2026: version 0.5.1, README with pictures, a website redesign

- **README:** short, sectioned (in one minute, download, set up in 3 steps, features by area with the real screens, privacy, progress, how it works), pictures from `website/src/img/`.
- **Website:** a glass top bar that tightens on scroll, a drifting glow in the hero, "at a glance" cards (7 ready-made decks, 0 accounts, free safety, nothing goes online), a gliding strip of everything it does, sections that rise into view (still for reduced motion and without JavaScript), cards that lift on hover, a footer with columns.
- **YouTube chat from OBS:** asked; not possible. OBS shows YouTube chat in its own dock after signing in to YouTube there, but obs-websocket doesn't pass chat on. The phone's YouTube chat button opens the same page.

## 21 November 2026: version 0.5.0, live chat with no account

- **Asked:** streamers use their phone to read chat; it should be free and need nothing (no YouTube account or API key). Smooth scrolling.
- **Decided:** Twitch chat is read anonymously, the way anyone can watch a channel's chat (Twitch's chat server over a WebSocket, a "justinfan" name, read-only), by the laptop, and passed to the phones as plain text. This replaces "Twitch chat waits for accounts" for reading; writing in chat, markers and anything else with an account still wait. YouTube can't be read without its account-based API, so the phone opens YouTube's own chat page (from a stream link, or the channel's live page from "@name"). Kick stays later.
- **Phone:** a chat button in the header with a count of new messages; chat over the keys with the bottom bar still there; it glides to new messages and stays put while the person reads back, with **New messages ↓**. Bigger text applies.
- **Privacy:** chat goes from Twitch to this laptop and the person's phones only; nothing is kept after the app closes. The Android app opens YouTube links only.

## 21 November 2026: version 0.4.0, the phone's own name, Try it

- **Checked against everything the owner asked in this chat;** two gaps closed:
- **The phone's own name:** the Android app now sends the name the person gave the phone (Settings › About phone; Android's `device_name`, readable without a permission on Android 7.1+), and its model separately. A phone saved earlier under its model gets the owner's name; a name typed on the laptop stays. A browser still sends the model only.
- **Try it:** the key panel in the editor runs the key being changed, on the laptop, before saving. Checked like a settings-file key; not counted as a favourite.

## 21 November 2026: version 0.3.0, two-way keys, editing apps, every module written up

- **Two-way keys (module 17):** a key with one action can hold a second job (`second` in the settings file): taps take turns. The laptop counts the turns, per deck, and tells every phone (`second` in the state message), so the phone shows the job the next tap does, with "Then: …" under it. A failed tap keeps its turn. The second job is an action or steps, never a folder or another two-way key; it counts for every safety check like any key.
- **Editing apps (module 23):** an Editing template and an "Editing" group in the editor for DaVinci Resolve, Premiere Pro, CapCut and Photoshop, using each app's default shortcuts (they were held back because shortcuts can be changed; the hint now says to use Press a shortcut if so). Untested in each app.
- **Write-ups:** the design and doc steps of modules 2, 3, 4, 5, 7, 10, 18 and 23, from the screens as built; `docs/design/README.md` lists the real screens as the design record, and the OBS panel has its own picture.
- **README:** the website link, what it does today, progress and what's left.

## 21 November 2026: version 0.2.0, mic everywhere, working hours, no black screen

- **Mic everywhere (module 18):** keys for Windows' own microphone mute (on/off, mute, unmute) through pycaw, for calls, games and OBS at once. The key says what Windows reads back afterwards, never what was asked. Only the mute switch is touched: never a level or any audio. On the Everyday template's Laptop page. Untested on the owner's laptop.
- **Working hours (module 26):** a deck can come up on chosen days between two times (this laptop's clock; past midnight works). It comes up when they start and the deck from before comes back when they end, unless the person changed decks; never while live. In the settings file: `switchWhen.hours` with `days`, `from`, `to`.
- **Android app, laptop off:** it opened to a black screen while the laptop app wasn't running. Now it looks for the laptop first (2.5 s), shows "Connecting…" or "Can't reach your laptop" with what to do, keeps looking by itself, and a page that hasn't loaded in 10 s goes back to that screen.
- **Adding decks from a file** dropped their bottom-bar keys; it keeps them now (switching rules stay per laptop, as before).

## 21 November 2026: version 0.1.0, work without OBS, start over, the app's own name

- **Window froze at its first start:** pywebview hands the page every public part of the window's helper object, and walks into public attributes. The helper held the window itself in a public attribute, so the first page load crawled the whole window and its Windows controls. Everything but the four calls the page may make is private now, and a test checks it. The icon is set with a posted message, which never waits.
- **The app's own name in Task Manager:** the Windows build adds `KreZ Control.exe`, a copy of Python's windowless program with the app's name, icon and version (rcedit, MIT, build tool only). The installer's shortcuts and the window use it.
- **Green leaf:** the window goes into Windows' efficiency mode (EcoQoS and low priority) while it's in the background, and back to full speed when used. The deck process itself never does: when OBS keeps a weak laptop busy, a low-priority deck could make Panic late.
- **Sidebar:** one list, most used first: Home, Deck, Mic Guard, In OBS, Phones, Settings, Check connection, About.
- **Work without OBS:** `useObs` in the settings file (written only when off). Off: the app never looks for OBS, OBS pages leave the sidebar, the tour skips OBS steps. Picking only work decks at the first question turns it off; adding a Streaming deck turns it on. A new install no longer builds a Streaming deck before the first question is answered (the stand-in OBS still does, for practice).
- **Start over:** Settings › Start over. Copies the settings to `before-start-over/` first; can also forget phones and key counts.
- **Versions:** every pull request to `main` raises the version: the last number for fixes, the middle one for new features. The Version check fails otherwise. This update is 0.1.0.
- **Website:** a "No OBS? Still useful." section, new feature cards (bottom bar, drag and drop, key sizes), Settings and bottom-bar pictures, list and small key pictures, and more help answers. New Docs pages: "Use it for work", "Settings and quitting".

## 21 November 2026: a window of its own, and an easy Quit

- **Asked:** quitting meant finding the tray in the taskbar's hidden icons; and a standalone app, not a browser window.
- **Decided, window:** the app opens in its own window: pywebview (BSD-3-Clause) on Microsoft WebView2, which Windows 10 and 11 already have, with our name and icon on the taskbar. It runs as its own small process, so the deck never waits on the window and a window crash never stops the deck. If pywebview or WebView2 can't start, the Edge app window opens as before. A second open brings the window to the front instead of opening another.
- **Decided, quitting:** **Quit** at the foot of the sidebar and on Settings stops the whole app (phone link, Mic Guard, tray); the stream carries on. Closing the window asks **Keep running** or **Quit**, with **Remember my choice**; Settings › Quit changes the answer.
- **New packages, all checked:** pywebview, pythonnet (MIT), clr_loader (MIT), proxy_tools (MIT), bottle (MIT), cffi (MIT), pycparser (BSD-3-Clause), typing_extensions (PSF). proxy_tools is published as source only: the Windows build turns that exact version into a package first.
- **Light on old hardware:** WebView2 is the same engine as the Edge window it replaces. The 100 MB target is for the app itself; the window is closed while streaming, as before. Measure it on the owner's laptop.

## 21 November 2026: the bottom bar holds your favourite keys

- **Asked:** a Mic tile repeats the Mic button on the bottom bar; Clip belongs on the bar too. Think about the experience.
- **Decided:** a deck can pin up to two of its own keys to the phone's bottom bar: Mic, pins, Undo, Panic. Panic stays last, on the side the person chose. The bar is the same on every page, so pinned keys are always one tap away. A new Streaming deck (from OBS or the template) has no Mic tile and pins **Clip**; the Gaming template pins Clip too. Existing decks are not changed: their Mic tiles stay until the person removes them.
- **How to pin:** in the deck editor, drag a key onto "Bottom bar on the phone", or press **Pin to the bottom bar** in its panel. **Unpin** puts it back on the page. A folder can't be pinned. The phone never pins: like every edit, it happens on the laptop.
- **Settings file:** each deck's `bar`, a list of up to two keys; the phone presses one as `b.0` or `b.1`.

## 21 November 2026: QR scanner fix, a Settings page, drag and drop, key sizes, a richer look

- **QR scanner:** it closed the moment it opened. The scanner screen asks for the camera through `androidx.core`, which the build had left out. `androidx.core` 1.0.2 (Apache-2.0) is now in the app, and the Android build checks the APK holds every class the scanner needs.
- **Sidebar:** the things used every day come first: Home, Deck, Mic Guard, In OBS. Then Phones, Settings, Check connection, About. (Later the same day the owner asked for one list in this order, without two parts.)
- **Settings page:** saving decks to a file and adding decks from a file moved here from the Deck page, along with Suggestions (on/off, Forget the counts) and Show the tour again.
- **Suggestions are rare:** they need at least 30 presses on a deck, and each favourite at least 5. Scene keys never count, since you press them all stream long and their order follows OBS. **Not now** rests every suggestion for 14 days; before, a new set of counts brought the card back at once. None show while live.
- **Drag and drop:** while editing, drag a key to a new place, or onto another page's tab. ← and → stay for keyboards.
- **Key sizes on the phone:** Large (2 across), Medium (3 across, the start; before it was 2), Small (4 across) and List (one a row). The owner found the keys too big. Large and Medium keep the 96 px rule. Small and List go down to 56 px, still past the 44 px tap target. Brand and CLAUDE.md say so.
- **Look:** same colours, more depth: soft gradients on keys, cards and the background, a glow on keys that are on, and lit primary buttons. High contrast stays flat black and white.

## 21 November 2026: phone names

- **Asked:** two phones both saved as "Phone" and got mixed up; use the phone's own name if possible.
- **Decided:** names are unique on the laptop: a taken name gets " 2", " 3" and so on (case does not matter). When a phone connects it sends its model; the Android app reads Android's maker and model, and a browser reads the model from Chrome's user agent. The model replaces only a default name ("Phone", "Phone 2"); a name typed on the laptop stays. **Rename** on the Phones page sets any name up to 40 characters.
- **Why the model, not the owner's name for the phone:** Android lets an app read the user-set device name only with extra permissions, and a web page cannot read it at all. The model is free to read and needs no permission. It leaves the home network only as far as the laptop.

## 21 November 2026: scanning in the Android app, and opening it from a camera scan

The owner: a camera scan opens the browser, not the app; add a scanner, and open the app if it's installed, the browser if not.

| Choice | Why |
| --- | --- |
| ZXing (zxing-android-embedded 4.3.0, core 3.3.0), Apache-2.0 | Open, small, works without Google services on old phones; core 3.3.0 keeps Android 5 |
| The QR code stays a normal web link | It must keep working with no app at all |
| On Android, the page offers "Open in the app" through Chrome's intent link with a browser fallback | Chrome opens the app if it's installed and comes back to the browser if not, with no guessing |
| The app's own link scheme (`deckpair://`), not web links | No other website or link can ever open in the app |
| The app accepts only home-network addresses (10.x, 172.16–31.x, 192.168.x, 127.x) | A link from elsewhere can't point the app at a stranger's server |
| Nothing connects in the browser until the person picks app or browser | One phone, one connection |

## 21 November 2026: the first-run tour

| Choice | Why |
| --- | --- |
| The tour points at the real controls on the real pages, not pictures | People learn where things are by seeing them |
| Five steps, skippable, once per laptop, replayable from About | Short enough to finish; never in the way twice |
| The phone's tips show only the lines that apply to that deck | A one-deck, one-page phone doesn't need "swipe" or "tap the deck's name" |

## 21 November 2026: favourites

| Choice | Why |
| --- | --- |
| Count presses per key and the day of the last one, nothing else | Enough for "favourites" and "quiet keys"; no timeline of the person's day |
| Kept in usage.json on the laptop; "Forget the counts" in About | The privacy promise; the person can wipe it |
| Suggestions only, applied on a click; "Not now" remembered | The deck is the person's; the app asks first (feature map, personal rules) |
| Wait for two pressed keys, and for two weeks of the deck in use, before suggesting | No suggestions from too little to go on |

## 21 November 2026: decks that switch by themselves

| Choice | Why |
| --- | --- |
| Off by default; turned on per deck, by ticking programs | People choose what the app looks at |
| Only the program's file name is read, never window titles | Titles hold document names, chat and more; the privacy promise covers them. So browser tabs (Meet, Slides) can't trigger a switch |
| Edge-triggered: a switch happens when the program in front changes | A deck picked by hand must stay picked |
| One live deck; the deck from before comes back when the stream ends, unless the person changed it | Going live shouldn't cost the deck you were using |
| Looked at every 1.5 s, only while some deck names a program | Light on old laptops; nothing runs for people who don't use it |
| The editor saves to the deck it was editing | A deck switching by itself must never put edits into the wrong deck |

## 20 November 2026: every scene, vertical streams, a UI pass

The owner: "I have more than 10 scenes and only the first 8 are there"; "people do vertical streams now"; "make the UI better, some elements are not in the right places".

| Choice | Why |
| --- | --- |
| No limit on scene keys: up to 9 scenes share the first page with Mic, Cam and Clip; more get "Scenes" pages and a "Controls" page | The old limit of 8 dropped scenes silently; scenes are the keys streamers use most |
| Scenes added to OBS later are offered, not added by themselves ("Add them", "Not these") | The deck is the person's: some scenes live inside others and never need a key |
| Vertical streams through the Aitum Vertical plugin's own obs-websocket requests, taken from its source | It's how most OBS streamers stream vertically; OBS's own canvas support in obs-websocket is partial (OBS 32.1 notes) and couldn't be checked from here |
| A vertical scene switch is confirmed by asking the plugin, and a clip by its "saved" event | The plugin answers "success" whatever happened; the phone must never guess |
| The vertical status shows only on a deck with vertical keys | People who don't stream vertically never see it |
| A phone on its side puts the bar on the right | Landscape left keys about one row; now they get the height |
| The app window opens at 1100×700 | 1180×800 didn't fit a 1366×768 laptop screen |

## 20 November 2026: the check before going live

| Choice | Why |
| --- | --- |
| The check happens when a key starts the stream, not as a separate screen to remember | It catches the mistake at the moment it matters, which is the product's promise |
| It holds the stream back and shows the problems; **Go live anyway** is always there | Safety, but the streamer decides; a false alarm must never stop a stream |
| It reads only what the app already follows from OBS | Instant on an old laptop, and no new access to anything |
| A key with steps is checked at its stream step | A "Go live" key that unmutes first shouldn't be stopped for a muted mic |
| Free forever, with Panic and Mic Guard | CLAUDE.md: safety is never paywalled |

## 20 November 2026: make it yours

| Choice | Why |
| --- | --- |
| How the deck looks is kept on each phone, not in the settings file | Two phones (or a phone and a tablet) want different sizes; nothing to sync |
| Key size is a choice of three, by keys across (three, two, one), not a slider | Simple to pick on a small screen; every size keeps keys at least 96 px tall |
| Key colours are six decoration colours; never green, red or yellow | Those mean on, muted and warning on the deck (brand.md); a key's own colour must never be read as a state |
| A key's colour shows on its icon and a thin top stripe, not its border | The border ring is how a key says it's on or muted |
| "Automatic" icons follow what the key does; a chosen icon stays | Picking an icon once shouldn't be undone by changing the action |
| Mic Guard's warning always buzzes, even with "Buzz on a tap" off | Safety stays on |

## 20 November 2026: folders, and decks from scratch

| Choice | Why |
| --- | --- |
| Folders are one level deep: never a folder inside a folder | Never more than one tap from home on a small, old phone |
| Opening a folder happens on the phone alone; nothing is sent | Instant, and it works the same while the laptop is busy |
| **Back** is the first key on every folder page, and the phone's own Back button closes a folder | A big target where the thumb already is; Back does what people expect |
| An "empty deck" template (**My deck**) can be added as often as wanted | People who build their own decks shouldn't have to delete a ready-made one first |

## 20 November 2026: sharing decks as files

| Choice | Why |
| --- | --- |
| A decks file holds decks only, never Panic, Mic Guard or phones | Safety settings and pairings belong to one laptop; a shared file must never carry them |
| Adding always shows a preview first, and names keys that open apps, files or websites, type text or press shortcuts chosen by the file | A file from someone else could hold a key that runs a program; the person decides with that in front of them |
| Fixed controls (Teams: mute, Lock) aren't in that list | They name nothing to open or type; listing dozens of them would hide the ones that matter |
| Clashing names get a number ("Meetings 2"); an unused empty deck makes way; the phone keeps its deck | Nothing the person has is replaced, and a stream in progress isn't disturbed |
| Saving happens in the app window as a download; adding is the laptop only, never the phone | The phone can never create a key that runs a program |

## 20 November 2026: keys with several steps

| Choice | Why |
| --- | --- |
| Steps run one after another, each after OBS or the laptop says the last one is done; the first failure stops the rest | "Never guess": a later step never runs on top of one that didn't happen |
| Panic stops a key that's still running its steps | A "Go live" key must never unmute a mic that Panic just muted |
| One key runs its steps at a time; other keys, Panic and Undo still work meanwhile | Two routines interleaving would be impossible to follow |
| A wait is a step type (0.1 to 30 s, 60 s in a key), never a whole key | Waits exist to space steps; a key that only waits does nothing |
| The phone hears "Step 2 of 4" from the laptop as each starts; a wait isn't reported as slow | A long routine shouldn't look stuck, or say "Still trying…" while it waits on purpose |
| A key that ends the stream in any step must be held | The same protection as End stream |

## 20 November 2026: lots of micro controls; decks for every job; smoother screens

The owner: we're not only about OBS; we're making a brand with lots of micro controls, easy to use but detailed, with a smooth UI.

| Choice | Why |
| --- | --- |
| A micro control is one entry in the action registry: a fixed shortcut, the app window it needs in front, and whether it must be held. 45 of them for work, Slack, Teams, Zoom, Meet, slides and Discord | Each new control is one line; the editor, phone icons and checks follow by themselves |
| App keys bring the app's window to the front (program name, or the browser tab's title for Meet and Slides), then press the app's standard shortcut. No app open: nothing is pressed, and the phone says so | Teams and Zoom only listen when they're in front; pressing keys into the wrong window could do harm |
| Leave a call needs a hold, like End stream | One slip must never end a call |
| Discord keys don't change the window; the docs say to add the keys in Discord's Keybinds | Bringing Discord forward would pull you out of a fullscreen game |
| Editing-app keys wait | Their shortcuts change between versions and settings; they ship once tested with each app |
| Decks (profiles) are shared by all phones; one Panic for all decks | The laptop keeps one deck in use; safety doesn't change with the job |
| "What will you use it for?" shows once, also for people who already have a deck, with their deck marked "Already one of your decks" | Existing users find the new decks; nothing they have is replaced |
| A deck with no OBS keys never mentions OBS; the Mic/Undo/Panic bar shows on an OBS deck or while OBS is open | Someone who never streams shouldn't see OBS warnings; a streamer on a Meetings deck keeps Panic |
| Phone: pages swipe (CSS scroll snap), the screen never scrolls as a whole, press and hold feedback, sliding sheet and messages; all motion off when the phone asks for less | Feels like an app on an old phone, with nothing heavier than CSS |

## 20 November 2026: personal, not one size fits all; a private Studio for the owner

The owner: people use it for streaming, work, day to day and more, each in their own way, so make it personal and dynamic. And give the owner a private place on the website for plans, wireframes, screens and branding.

| Choice | Why |
| --- | --- |
| Starting points are template files in a catalogue (Streaming, Meetings, Work, Everyday, Editing, Presenting, Gaming, more later) | A new kind of user is one data file, not new code |
| Personal in layers: you tell it, it looks at installed apps (opt-in), it learns favourites (on the laptop), it follows what you're doing (opt-in), you shape how it looks | Each step is useful alone, and each can be switched off and cleared |
| Personal data never leaves the laptop and phone; app names only, never contents or keystrokes | The privacy promises apply to personal features too |
| The owner's Studio is encrypted with AES-256-GCM (key from the passphrase by PBKDF2, 400,000 rounds), unlisted, not indexed, and reached only through the footer logo | Netlify's own password protection needs a paid plan; encryption keeps it private on the free plan even if someone finds the address |
| The public site shows only what's coming in plain words; internal plans stay in the Studio | Normal visitors see what matters to them |

## 20 November 2026: a control deck for streaming and work

The owner widened the product: not only OBS, but a deck for streaming, meetings, editing and everyday work, with swipeable pages, folders, multi-step keys, profiles, Teams/Slack/copy-paste style keys, import/export and a docs section.

| Choice | Why |
| --- | --- |
| Everything is planned in [feature-map.md](feature-map.md), with wireframes in [design/wireframes.md](design/wireframes.md); modules 15 to 21 build it | One list of what exists, what's next and what waits |
| An action registry first (module 15): each action type defined once and used by the editor, the runner, the phone and the settings checks | So adding the next hundred actions is one file each, not edits in five places |
| Settings version 2 (profiles → pages → keys) converts version 1 files by itself and keeps a backup | Nobody loses a deck |
| Meeting apps through their own keyboard shortcuts, after bringing their window to the front | Works with Teams, Zoom, Meet and Discord without accounts, and reads nothing from the call |
| Anything that needs an account or an online service (Slack status, Twitch chat, Spotify, smart lights) waits | The owner's "code first, no accounts or backend yet" |
| Words: "control deck" for the product in general; "stream controller" where the page is about streaming | The product now does more than streaming; still never "Stream Deck" (Elgato's mark) |

## 20 November 2026: practice mode can't be missed; Check connection

The owner's first real test: the phone connected and its screens changed, but nothing happened in OBS. The likeliest cause is the Start menu's "try without OBS" entry: it runs a stand-in OBS, so keys light up while the real OBS hears nothing. Now practice mode shows a yellow banner on the phone, in the app window and in the OBS panel. And a **Check connection** page in the app window tests each link in order (real OBS, OBS's settings, remote control, password, a live test, phone, home network, Windows' Public/Private Wi-Fi) with a plain fix for each, and **Copy details** for a report without any password.

## 20 November 2026: a proper app window

The owner: "when I open the app it opens a website; I want a proper app." The laptop app now opens its own window: Microsoft Edge in app mode, which every Windows 10 and 11 PC has, so no new package and nothing GPL. It shows a real app screen (module 6 in [modules.md](modules.md)) instead of the Setup page. Closing it leaves the deck running in the tray; the Start menu icon or the tray brings it back. A native toolkit or pywebview was the alternative: more to install and test for the same Edge engine underneath.

## 20 November 2026: the name is KreZ Control

The owner renamed the product "KreZ Control", said "Crazy Control", replacing "KreZ Pad". Only `APP_NAME` changed in the code; the downloads, the website and every screen follow it. Settings stay where they were, because their folder isn't named after the product. Download file names change with the name (`KreZ-Control-setup-…`). Not yet checked: the five name checks in [brand.md](brand.md#name).

## 20 November 2026: module by module, one branch, a download website

The owner asked to build one module or screen at a time (basics, design, doc, code), to keep one clearly named working branch, and for a download page on Netlify.

| Choice | Why |
| --- | --- |
| `docs/modules.md` lists every module with its four steps and where it stands | One place to see what is done and what comes next |
| `develop` is the working branch; each module gets a short `module/<name>` branch, deleted after merging | Few branches, each with an obvious name |
| The website's build fetches the downloads with a read-only token and Netlify serves them | The repository is private, so GitHub's own download links don't work for visitors. Making it public is the open-source decision, still on hold |
| A new release asks Netlify to rebuild (a build hook in GitHub's secrets) | The page always has the newest files without anyone pressing a button |
| No analytics, cookies, outside fonts or scripts on the website | The privacy promise applies to the website too |

## 20 November 2026: a real installer

The owner asked for an easy, exe-style install. The release now has a Setup.exe made with Inno Setup (its licence allows closed, commercial apps; only its small installer program goes into Setup.exe).

| Choice | Why |
| --- | --- |
| Installs for the current Windows user, no admin password | Fewer prompts; works on a locked-down PC |
| Start menu shortcut, optional desktop icon, optional "start with Windows", uninstaller in Settings › Apps | What people expect from a Windows app |
| Starts with no black window (pythonw); messages go to `app.log` in the settings folder | A window that must stay open confuses people, and closing it would stop the deck |
| Starting it twice opens Setup instead of a second copy | Clicking the icon again is the natural way to find Setup |
| Each build installs, starts and uninstalls itself on a Windows machine in GitHub Actions before release | A broken installer never reaches the owner |
| Still unsigned: Windows shows "protected your PC" once | Only a code-signing certificate (paid) or the Microsoft Store removes that. The Store stays the plan (stage 3) |

## 20 November 2026: downloads on GitHub, an OBS panel instead of a plugin, the first design

The owner asked for downloads of the PC app, the phone app and an OBS plugin on GitHub, and for Claude to design the screens.

| Choice | Why |
| --- | --- |
| Every push to `main` replaces the release "Latest test build" (a Windows zip and an Android APK); a tag like `v0.1.0` makes a named release | One link that always has the newest build |
| No OBS plugin. Instead, a panel inside OBS: Docks › Custom Browser Docks with an address from Setup | Everything a plugin would add here works without one, because remote control is built into OBS. A plugin would have to be GPL in its own public repository and rebuilt for each OBS release (15 November decision) |
| The Windows build is Python's official embeddable package plus a Start file, not an .exe | No compiler and no GPL packing tool; easy to rebuild. The Store's MSIX still comes in stage 3 |
| The Android app is Java with no libraries, a WebView around the same page | Nothing to licence, smallest app. The plan said Kotlin; Java needs no extra plugin for 300 lines |
| The Android test builds are signed with a throwaway key kept in the repository (`android/test-signing.p12`) | So each new build installs over the last. Google Play builds will use a secret key that never enters the repository |
| The app's minimum Android is 5.0 | The owner's old phone isn't recorded yet; Android 5 is as far back as the WebView we need goes |
| The laptop key for Setup and the panel is kept in a file | The panel's address in OBS keeps working after a restart |
| Design: our own outline icons on every key, a "Rec" mark, cards on Setup, the logo as a drawn icon (`project_control/system/icon.py`, `ui/phone/logo.svg`) | Never colour alone: every key says what it is in a picture and a word. No icon library to licence |
| A yellow warning while live with the replay buffer off | One of the two mistakes the product promises to catch: "Clip" would save nothing |

## 20 November 2026: the first usable deck, written

The owner asked for all the code now, to test later. Stage 2's app is written and tested against the stand-in OBS and a real Chromium: `python -m project_control` (add `--fake-obs` to try it without OBS).

| Choice | Why |
| --- | --- |
| The phone's fixed bar is Mic, Undo, Panic | Mic and Panic in the same place on every screen; Undo sits next to Panic, where a mistaken Panic is fixed |
| Keys that don't need OBS (sounds, music, shortcuts, apps, websites) still work while OBS is closed | They don't depend on OBS; greying them out would be guessing wrong |
| Mic Guard starts at -40 dB until it is measured | Stage 1's test 3 gives the real number; until then this is a starting guess, stored in the settings file as `thresholdDb` |
| Panic on the laptop is Ctrl+Alt+P, Undo Ctrl+Alt+U | Panic must work without Wi-Fi or the phone. If another app holds a shortcut, the app says so |
| The QR warning: "Don't show this window on stream" | Anyone who scans the code can press the streamer's keys |
| No ElevenLabs for now | The owner offered it. Nothing in stage 2 needs a generated sound: alerts buzz the phone and never play on the laptop. If starter sounds come in stage 4, they would be made once by us and shipped as files, never fetched by the app, and only if the account's plan allows commercial use |

Not tested yet, because they need Windows: the tray icon, the two shortcuts, sounds, music keys, shortcut keys and opening apps (`project_control/system/win/`). The owner's steps are in [try-the-app.md](try-the-app.md).

## 20 November 2026: code first, everything else after the owner has used it

The owner's direction: work only on the project code for now. Build every feature free, the owner uses and tests it, and only then decide pricing, which features are Pro, accounts, and any backend. Until then, the slow waits (name search, Microsoft and Google developer accounts) are not started and not raised; they come back when there is something to put in a store.

## 20 November 2026: keys, Panic and Undo

`project_control/core/actions.py` runs every key type, Panic and Undo, and answers only after OBS confirms.

| Choice | Why |
| --- | --- |
| Panic steps are limited to scene, mute, unmute, hide and show; no toggles | Panic must end in the same place every time, and Undo must know exactly what to put back |
| Panic learns what is on first (two quick requests), then sends every step in one batch | Undo needs the "before"; one batch hides everything together |
| A step that fails doesn't stop the rest; the answer names what failed | Hiding most things beats hiding nothing |
| The Cut is found by its kind, not its name, and the streamer's own transition is put back after the switch | OBS translates "Cut" into the user's language |
| Shown or hidden acts on the live scene unless the key names a scene | That's what is on screen when the streamer presses it |

To check on real OBS in stage 2: that putting the transition back right after a Cut doesn't change the Cut, and the time from Panic to fully hidden (target under 300 ms).

## 20 November 2026: the name is KreZ Pad, for now

The owner chose "KreZ Pad" as the name for now, replacing "EZ Dock". It is set in `APP_NAME`; nothing else in the code carries the name (the phone's signing code was renamed `PhoneSign` so it doesn't either). No name check has been run on it yet: the five checks in [brand.md](brand.md#name) and a lawyer's view still come before any money is spent on the name.

## 20 November 2026: the settings file

| Choice | Why |
| --- | --- |
| Toggle actions (`mute.toggle`, `show.toggle`, `record.toggle`) next to plain on and off | A key usually flips; Panic needs a step that always mutes or hides, whatever the state |
| No `stream.toggle` | Ending a stream is a hold-to-end key of its own; one tap must never end a stream by surprise |
| Panic takes OBS steps only (narrowed later the same day to scene, mute, unmute, hide and show) | They all fit in one OBS batch with a Cut, so everything hides at once; a sound or a hotkey can't |
| A broken file is moved aside, not fixed or deleted | The streamer keeps their work, and the app still starts |
| A newer file is left untouched | Going back to an older version must never wipe a deck |
| Every problem is listed with its place in the file | One bad key shouldn't take several restarts to find |

## 20 November 2026: how phone messages are signed

Stage 2 started with the one part that needs no hardware numbers: signed, numbered phone messages. The stage 1 tap test checks the pairing code once and then trusts the connection; the real app can't.

| Choice | Why |
| --- | --- |
| The phone sends each message as text inside an envelope, `{"m": "<message>", "sig": "…"}`, and signs that exact text | JavaScript and Python would otherwise have to write the same JSON character for character before signing |
| HMAC-SHA256, written out in plain JavaScript (`sign.js`) | Chrome only gives web pages its crypto on `https://` or `localhost`; ours is `http://` on the home network |
| A fresh random challenge per connection, carried in every message, plus a rising number | A recorded message can't be replayed in the same connection or a later one, and the laptop needn't remember numbers between runs |
| One secret per phone, in its own file | Removing one phone locks out only that phone; a shared layout never carries secrets |
| More than 20 presses a second is refused without closing the connection | A stuck screen can't flood OBS, and the phone stays connected |

## 16 November 2026: the name is EZ Dock

The owner chose "EZ Dock". It is set in `APP_NAME`, and every screen and script picks it up from there. The repository and the code folder keep the old working name, Project Control, because users never see them and renaming them would only break links.

A first look found EZ DOCK registered in the US for floating boat docks and dock design, which is a different business, and no live registration for software. That is better than "Deckhand" did. It is still only a first look: the five checks in [brand.md](brand.md#name) and a lawyer's view come before any money is spent on the name.

## 16 November 2026: start building under the working name

The owner's call: stop deciding and start building. The product is called "Project Control" in `APP_NAME` until a real name is chosen. The name, public source, licence keys, yearly plan and continuity promise stay open in the table further down, and nobody needs to decide them before there is a working product. The rule against GPL and LGPL packages stays, because it keeps the licence choice open.

Stage 1 was written the same day. Choices made while writing it:

| Choice | Why |
| --- | --- |
| The three test scripts sit on real, tested parts (`project_control/`), not throwaway code | The OBS client and Mic Guard's logic carry straight into stage 2 |
| A stand-in OBS ships with the code (`--fake-obs`) | Tests run on any computer, and anyone can try the phone page without OBS. It later becomes the demo mode |
| The QR code's secret sits after the `#` in the address | That part of an address is never sent over the network when the page loads |
| A typed 6-digit code works as well, and locks after 10 wrong tries | Old phone cameras often can't read QR codes |
| Tap speed is reported two ways: measured (finger down until the phone knows) and estimated (finger down until OBS confirms) | The phone's and laptop's clocks can't be compared, so the second number is half the travel time plus OBS's own part |
| "Talking" is 1.5 seconds of steady sound within the last 3 seconds | In tests it catches speech in about 2 seconds and ignores typing and a single cough. The real mic may need other numbers; test 3 will tell |
| The Mic Guard test mutes the mic in OBS itself and puts it back | Every try starts from the same state. It warns the owner not to run it while streaming |
| The test page tries two ways of keeping the phone screen on | If either works on the old phone, the web page gets it for free; if not, the Android app does it in stage 3 |

## 15 November 2026: full review of the plan

Every doc, every screen and the timeline sheet were checked, and each claim was tested against today's facts. The plan was sound. Five findings changed it.

### What we found

1. **A library in our list would have forced the whole app to be open source.** `obsws-python` is GPL-3.0-only ([PyPI](https://pypi.org/project/obsws-python/)); shipping it inside a closed app isn't allowed. `pynput` and `pystray` are LGPL, which is awkward inside a Store package. All three are replaced.
2. **"Deckhand" is taken for software in the US.** DECKHAND is a registered trademark in classes 9 and 42, owned by Real Time Data Pty Ltd, who sell an app called [Deckhand Pro](https://apps.apple.com/app/deckhand-pro/id1494982202). This comes from a [trademark database](https://markinton.com/trademark/deckhand-88914917) (registration 6629861); confirm it on the USPTO's own search before acting. The three backup names each showed existing uses too.
3. **Mic Guard doesn't need the microphone.** OBS already reports a mic's level while it is muted ([OBS source](https://github.com/obsproject/obs-websocket/blob/master/src/utils/Obs_VolumeMeter.cpp), lines 78–89). We read that number, so the app never opens the mic, and no OBS plugin is needed for it.
4. **Real streamers came too late.** The old plan built for 80 days before anyone else touched it. The 14-day Google Play test and the store reviews were also left to the end, where they would have blocked the launch.
5. **Some promises contradicted each other.** "Never stream muted" and "safety stays free", yet the silent-mic warning was Pro. "No tracking", yet two release gates needed tracking. Mic Guard was "within 1 second" in one doc and "3 seconds" on the screens.

### What changed

| What | Before | Now | Why |
| --- | --- | --- | --- |
| OBS library | obsws-python | Our own small client on aiohttp | Finding 1; also one less dependency |
| Shortcuts and music keys | pynput | Direct Windows calls that only send keys | Finding 1; pynput can watch every key press, which we promise never to do |
| Tray icon | pystray | Our own small wrapper | Finding 1 |
| Mic Guard's source | The Windows microphone | OBS's own meter; Windows' meter as fallback | Finding 3 |
| Silent-mic warning | Pro | Free | It is safety |
| Mic Guard timing | Within 1 s | After about 3 s of steady talking; no false alarm in 20 minutes of noise | A cough isn't talking; false alarms get safety features switched off |
| Phone app | A "helper" in stage 4 | A real Android app in stage 3, with the same screens | The owner asked for app support; it fixes screen-off, typing addresses and shared Wi-Fi |
| First outside testers | Day 81 | 3–5 streamers by day 43 | Finding 4 |
| Slow waits | At the end | Started early, running in the background | Finding 4 |
| OBS plugin | Stage 4 | Later, only if people get stuck | Its three benefits now come without it; C++ upkeep for every OBS release |
| Bluetooth backup | Stage 4 | Dropped | Android 9+ only, sends keys blind. Panic on the laptop keyboard and USB cover the need |
| Panic | Phone only | Phone, tray and a laptop keyboard shortcut | Safety can't depend on Wi-Fi |
| Login | Email login and our own licence server | Licence keys, no login at all | Less to build, no personal data held |
| Testers' download | A zip from this private repository | A private Microsoft Store link | Testers can't reach a private repository; unsigned downloads trigger Windows warnings |
| Security | Pairing code | Signed presses; the phone can't create keys that run programs; editor reachable from the laptop only | Other people on shared Wi-Fi, and web pages in a browser |
| Messages | No version, no reply to a press | Version, a reply to every press, state only on change | "Never guess"; fewer messages on old phones |
| Release gates | 99.5% crash-free sessions | Store and Play health reports, a 3-hour soak test | Finding 5 |
| Speed target | Under 150 ms | Half under 150 ms, 95 of 100 under 300 ms, with a game running | An idle laptop hides the problem |
| First run | "Under 2 minutes" | Gate: 8 of 10 new people within 3 minutes; aim 2 | Say only what we measure |
| OBS version | 28 or newer | 30 or newer | We test 30, 31 and 32 |
| Words | "stream deck", "co-pilot" for our product | "stream controller", "deck", "safety net" | One is Corsair's trademark, the other suggests Microsoft's AI |
| Kick | Pro feature | Later | Kick's official chat events need a public server, which would break our privacy promise |
| Money maths | Kept 86–93% of a sale | 70–80% in India and Europe once tax is inside the price | Prices must include tax there |
| Estimate | 120 days (110–141) | 110 days (94–138); plan on 130 | Plugin, Bluetooth and login removed; early testers and the Store added |

Stale facts corrected: Android developer verification has started (30 September 2026); Lemon Squeezy is being folded into Stripe; the rupee is near ₹94 to the dollar, not ₹88.

### Open: the owner decides

| Decision | Recommendation | Decide by |
| --- | --- | --- |
| The name | "KreZ Control", chosen on 20 November 2026 (replacing "KreZ Pad" and "EZ Dock"). Still to do: the five checks in [brand.md](brand.md#name) and a trademark lawyer's view, before paying for a domain, a store name or a trademark | Before the first store listing in stage 3 |
| Public source or closed | Make the source public before the public beta. It is the strongest proof of the privacy promises, and Python code can be read by anyone anyway. Choose between GPL (true open source) and a fair-source licence that forbids reselling. Until then we use no GPL or LGPL packages, so both doors stay open | Start of stage 5 |
| Licence keys | Keys we sign ourselves: they work offline forever and survive a change of payment provider, at the cost of not being able to cancel a refunded key. The simpler choice is the provider's own keys with a 30-day offline limit | Start of stage 6 |
| Yearly plan | Launch with pay-once only. It removes renewals, expiry and failed-payment handling, and repeat payments are awkward in India. Add yearly later if buyers ask | Start of stage 6 |
| A continuity promise | Adopt it: "If we ever stop, your deck keeps working: the free app never needs our servers, and we will publish the source." | Before selling Pro |
| First chat platform | Ask the first testers where they stream. In India that is usually YouTube, which needs approval and quota that take weeks | Start of stage 4 |
| iPhone app | Not yet. It needs a Mac and $99 a year. The web page works in Safari | After launch |
| Your setup | The eight questions in the blueprint were never recorded here. Fill in "Your setup" in `spikes/RESULTS.md` | Stage 1 |

### Checked and kept

Python and asyncio; plain HTML with no build step; one settings file; QR pairing; Panic with Undo; hold-to-end stream; editing as its own mode; the colour meanings and the tally dot (every text pair passes contrast); the free-forever safety rule; the merchant-of-record approach; India pricing; two-week loops.
