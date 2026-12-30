# Decisions

A short log of what we decided and why, newest first. When a decision changes, add a line here and update the matching doc in the same pull request.

## Open: the owner decides

From the review of 15 November 2026; on hold until there is a working product (CLAUDE.md).

| Decision | Recommendation | Decide by |
| --- | --- | --- |
| The name | "KreZ Control", chosen on 20 November 2026 (replacing "KreZ Pad" and "EZ Dock"). Still to do: the five checks in [brand.md](brand.md#name) and a trademark lawyer's view, before paying for a domain, a store name or a trademark | Before the first store listing in stage 3 |
| Public source or closed | The repository is public since 11 December 2026, with no licence yet (read, not reuse); public code is the strongest proof of the privacy promises. Still to choose: a licence, between GPL (true open source) and a fair-source licence that forbids reselling. Until then we use no GPL or LGPL packages, so both doors stay open | Start of stage 5 |
| Licence keys | Keys we sign ourselves: they work offline forever and survive a change of payment provider, at the cost of not being able to cancel a refunded key. The simpler choice is the provider's own keys with a 30-day offline limit | Start of stage 6 |
| Yearly plan | Launch with pay-once only. It removes renewals, expiry and failed-payment handling, and repeat payments are awkward in India. Add yearly later if buyers ask | Start of stage 6 |
| A continuity promise | Adopt it: "If we ever stop, your deck keeps working: the free app never needs our servers, and we will publish the source." | Before selling Pro |
| First chat platform | Ask the first testers where they stream. In India that is usually YouTube, which needs approval and quota that take weeks | Start of stage 4 |
| iPhone app | Not yet. It needs a Mac and $99 a year. The web page works in Safari | After launch |
| Your setup | The eight questions in the blueprint were never recorded here. Fill in "Your setup" in `spikes/RESULTS.md` | Stage 1 |

Decisions up to 22 November 2026, from the first app, are in [decisions-archive.md](decisions-archive.md).

## 24 December 2026: the second hand test (plan 4.47)

- **A press from a widget, a tile or the watch opens the link by itself**, does its job and lets go half a minute later. Staying connected all day would cost battery; saying Not connected made them useless.
- **The phone opens on its last deck, dimmed and not pressable**, until the PC answers. Old states are never shown as true: the keys' lights stay off.
- **Setup makes the decks as you pick**, not at its last step, so a phone that pairs in the middle has keys.
- **One Tab stop per group, arrows inside it**, as Windows' own apps do. Tab through 40 keys one by one was no way to work.
- **Counts start with the stream.** OBS counts missed frames from its own start, so a slow start hours ago warned all evening.
- **A key that a phone holds asks once on the PC.** Holding a mouse button is no habit on a PC, and one click or Enter ended a stream. A question with a named answer is.
- **The mic is wherever OBS has it:** its audio settings first, then a mic in the scene on air, then any other. A scene without the mic is quiet on purpose, so Mic Guard says nothing there.
- **Only the Windows app reads the PC's load**, the way Task Manager does; elsewhere the keys show dashes.
- **Text on the PC goes up to 150%** (90 to 120% before), in six steps on one slider, in setup too. On a new PC it starts at the step nearest under Windows' own text size. Past 120%, boxes with a set width get wider by `Theme.room` instead of cutting words; at 120% and under nothing moved.
- **Edit deck joins, it doesn't replace.** It keeps the settings as it opened them, and a save changes only what differs from that. A deck changed both there and elsewhere keeps what was edited in Edit deck.
- **Mute the mic everywhere means every mic**: Windows' own mute, and each mic in OBS that is on. OBS often listens to another mic than Windows does, and every screen shows OBS's mute, so one without the other left a mic live or a screen wrong. Any way a mic comes back on in OBS (a key, the phone, Undo, OBS itself) turns it on in Windows too. Mics that were muted before stay muted. In Windows only its default mic is muted, not each device: virtual cables that carry game sound or music are "mics" to Windows as well.
- **One change of the settings at a time.** A phone, OBS arriving and the person at the PC each change them on a thread of their own. A change is made on the settings as they are at that moment, and the file and the window follow what the hub has, never what somebody said a moment ago.
- **What it muted is kept in a file** (`muted-mics.json`), so a mic muted as the stream ended is found again the next day.
- **The connection is tested on a real Android system every week**, not with every change: it takes half an hour. A branch named `link/…` runs it too.

## 29 December 2026: calls and a loud mic (plan 9.30)

- **A key that presses another app's shortcut wins over the app's own.** The app lets its own shortcut go for about a tenth of a second and takes it back. A plain Press a shortcut key still reaches this app: someone may have made it to open the mini deck.
- **Join my next call opens only a link that joins a call**, https, on Zoom's, Teams', Meet's, Webex's or Whereby's own site. Anyone can send an invite, so any other link in it is left alone. The link can hold a password: it never goes to a phone, a log or the words on the key.
- **Late counts:** a call that's still on is opened before the next one, unless the next starts within 10 minutes.
- **A loud mic warns only while live**, after 5 separate seconds at the top in 20, and then waits 5 minutes. A warning at every shout would be switched off.

## 28 December 2026: one set of call keys (plan 9.29)

- **The keys for one call app left the list** (owner, from the mind map's "Could remove"): 15 Teams, Zoom and Google Meet keys that press the same shortcuts as the six Call keys. This changes 23 December's "the keys for one app stay". Answer and decline a Teams call, and record in Zoom, stay: no Call key does those.
- **An action that leaves the list still works.** It moves to `pc/core/src/actions/old.rs`: never offered, never found, never counted, but every deck, routine, shared file and backup that has it opens and runs as before. Taking an id away would stop a person's whole deck file from loading.
- **Four ready decks left with them:** Zoom, Teams and Google Meet are Meetings, PowerPoint is Presenting. What only they had moved over: Meetings comes up with Zoom or Teams, and has the In a meeting sign.
- **What a Call key can't do:** choose between two calls. With two call apps open it works in the one in front.

## 24 December 2026: the website without animations

- **Less movement is respected, and offered back.** Windows' Animation effects switch is often turned off for speed, so the still page says movement is off and has one button for it. The choice is kept on that device and applies to every page.
- **The still page is a design of its own**, not the moving one with parts missing: every hour of the day gets its picture.
- **A change to the website alone needs no new version**, so a fix like this one doesn't wait for the apps, and nobody is told to update an app that hasn't changed (docs/versions.md).

## 23 December 2026: better keys, templates and routines (plan 9.28)

- **A key earns its place by a job someone does.** Each new one answers a thing people do with other decks or ask those apps for; none was added to raise the number.
- **Call keys find the call by themselves:** the call app in front, else Zoom, Meet, Teams, then Discord. One page replaces three pages of the same keys. (The keys for one app stayed at first; they left the list on 28 December.)
- **Sleep, Restart and Shut down are held, and refused while live or recording.** Restart and Shut down wait 15 seconds in the app itself, and a second press stops them; Windows is then asked as the Start menu asks, never by force, so unsaved work can still hold it: a wrong tap on a phone in a pocket must never end a stream.
- **No key turns only the screens off.** On many newer laptops Windows then goes to sleep, and a stream would end.
- **Clips of a game without OBS use Windows' own Game Bar shortcuts.** They need one Windows setting, which the key's help names.
- **Browser and VS Code keys press the apps' own shortcuts**, like the editing keys: no plugin, no account.
- **An app's deck comes up with its app, on from the start** for a deck made for one app, with a tick to turn it off. A browser or a chat app that's always open never does it. The deck from before comes back when the app closes, and a stream keeps its live deck.
- **Bigger ideas left to the owner**, each needing an account, an app registration, or a change to a rule: a Twitch marker and clip, Discord's own mute state on the key, plugins, sharing decks online, the iPhone app.

## 23 December 2026: the hand test's fixes (plan 4.46)

The owner asked for all 26 problems, the ten ideas and the smaller points of beta.10's hand test (23 Dec: "Yes, fix all 26", "Also do cloud be better").

- **Panic's first steps set themselves.** Plan 6.71 only suggested them. When setup knows a scene to cut to and a mic, it fills Panic in, because a Panic that hides nothing is worse than one the owner hasn't read yet. Settings › Safety changes it at any time.
- **Edit deck starts simple.** Edit for each device, Select, the extra tabs, holds, second taps and shortcuts wait behind More tools; the choice is kept. A deck that already uses one of these shows it.
- **Levels is a page on the phone**, no longer a panel over the keys; one tool is open at a time, and a tap on a page's name closes it.
- **The phone's tools have their names under their pictures** (they were pictures only).
- **Large keys on the phone are two across**, and Medium stays three; on its side 5 and 6, on a tablet one fewer.
- **The phone asks for notifications with the deck open and nothing on air**, never as a stream starts.

## 22 December 2026: the website's new look (plan 3.12)

- **The moving page** (owner, after three rounds: "Good did best work"). A landing page, not a dashboard: no side menus anywhere, the docs included, no list of times down the side, no slide show, and calm colours: white, warm grey, black and one orange.
- **Numbers that say what you get**: 221 actions, 84% of them with no OBS Studio, 26 ready decks, 24 apps by name, zero accounts. Small shares like 5% or 6% are left out (owner). Each number is counted from the apps' own code, and a test fails when one is out of date.
- **Host Grotesk for headings**, on the website only; the apps keep IBM Plex.
- **The try-it deck and the clip are gone**: the home page's own deck and its Mic Guard and Panic tiles do the same, live.
- **Written for Chrome 95 and newer**, with no library: one script for the home page, one for every page. With Reduce motion nothing moves by itself, and a slow phone gets the light version.

## 22 December 2026: both apps finished to one look (plan 4.45)

- **Go live is back on Home, under the checks** (owner). One press runs the checks again; if something is left, it asks "Go live anyway?" first. The 12 December choice had taken it off Home.
- **The dock's buttons show what each person picks** (owner): icon and text, text only or icon only, once for Panic and once for the rest. Panic starts with both, so it's found in a hurry; the rest start with icons, as since 10 December.
- **While live is the second tab in the phone's Settings** (owner: "Move it up"). The owner then left the remaining small choices to Claude and tests both apps on the weekend: keys tick at a touch and the second tick on the PC's answer stays off until picked; PC Settings keeps the final design's grouped list.
- **Task Manager's green leaf shows while the app rests** (owner asked for it). It rests 30 seconds after its window is hidden, with no phone connected, OBS closed and nothing live or counting down, and wakes at once for any of them. While you use it there is no leaf, because Windows runs a program with the leaf slowly.
- **A step counter only where there are steps.** A form on one screen has none; pairing on the phone says "Step 3 of 3".
- **Keys are changed on the PC only.** The phone shows and presses them.
- **Things that save themselves have Undo, not Save** (a routine, a key, a sound).
- **A figure an app never shares is not shown**, instead of a card that says "not shared".

## 19 December 2026: bugs found while working

- **A bug found while working is noted, and the item in hand is finished first.** Then a small bug (one place, a few lines, no change to anything the owner chose) is fixed in the same batch; a large bug, or many, waits for the owner to say what to do (CLAUDE.md, How we work).

## 17 December 2026: vertical streams and kept history (plan 6.107)

- **Each stream of a show keeps its own start and end.** A show runs from the first stream live to the last ended (6.68). Inside it, OBS's own (horizontal) stream and the vertical canvas each have their own start, end and scenes, so a vertical stream alone has no horizontal chapters, and with both each list is timed from its own start.
- **The newest 100 streams are kept, however old** (`KEEP_STREAMS`). A file per stream is small, and a count never empties the list of someone who streams once a month.
- **A show goes on when OBS reconnects** while one of its streams is still live (the vertical plugin gives a new start after a reconnect, so a vertical stream still open counts), and **when the app restarts while live**: the newest unended show is resumed if OBS still has its stream; otherwise it ends at its last moment, never "live now" for ever.
- **The vertical plugin shares no speed or dropped frames**, so with only the vertical stream live the phone says "Not shared" for those keys rather than dashes that wait for ever. Its time on air counts from when the app saw it start (the plugin doesn't say).
- **One chapter list per stream.** The second near-same list (every scene change) shows only as a Copy button, and only when quick scene changes were left out of the chapters, with their count.

## 16 December 2026: stream health, the tablet's Live panel and the watch deck

The owner picked 6, 7 and 8 from the list of next features (plan 7.5 to 7.7).

- **Stream health is judged on the PC**, from OBS's own figures, and sent as warnings like Mic Guard's: one source, so every phone, the tray and the widget say the same, and nothing is guessed. Dropped frames warn at 2% of the last 10 seconds (at least 10 frames); the sending speed warns under half of the stream's usual speed (the middle of its healthy readings), never in the first 20 seconds and never under 300 kbps usual; 6 seconds with nothing sent, or OBS reconnecting, warn at once. A warning clears when the stream is clearly better (dropped under 0.5%, speed back over three quarters of usual) and all clear when the stream ends. They are not counted in the recap's Mic Guard catches. On the phone they can be hidden for this stream; they come back if they clear and happen again.
- **The tablet's Live panel** is a third side panel beside Chat and Work, shown first when there's no chat. Upright tablets (600 to 899 dp wide) keep five columns and no panel: a panel would push keys under 96 dp.
- **The watch deck goes through the phone**, never straight to the PC: the watch has no pairing secret, and the phone already holds the one link. It uses Google's Wear OS data layer (Google Play services, the Android SDK licence, not GPL), which joins only apps with the same id and signing key, so the watch app shares the phone app's. A phone without Google Play services has no watch link and nothing else changes. Panic on the watch runs after a 0.8 second hold, with no second question: Settings › Panic › Ask first asks on the phone's own button only, as Ctrl+Alt+P and the tray don't ask either. The watch shows the first six plain keys of the deck's first page; folders, sliders, number keys and keys held to end a stream stay on the phone. The website's download page gains the watch app with the next major release; until then it is in each GitHub release.

## 15 December 2026: a Christmas look, on by itself each season

The owner asked for a Christmas theme on the website and both apps, and approved the plan (plan 4.34). It goes ahead of the walk-test items and out as 1.0.0-beta.2. The website normally changes only with a major release; this is an exception the owner approved, because the decorations turn themselves on from 1 December and off on 7 January by each device's date, with no release. Decorations only: no red, nothing on the deck, Panic, the check or alerts, and the snow falls once for a few seconds, on the PC and the phone, so nothing keeps drawing.

## 14 December 2026: Now, Next, Later and the 16 production practices

The owner asked for every practice production apps follow, and for the working rules to keep new work smooth. The plan's top is now one Now, Next, Later list: one item at a time from Now, new wishes to Later until the owner moves them. The practices are phase 10. CLAUDE.md was shortened to the rules a session needs, and a check holds the cheap ones (the list names real rows; the website has no hidden area). Protecting main, gathering testers and the weekly look are the owner's, since GitHub refused repository settings from the cloud.

## 14 December 2026: Semantic Versioning and one changelog

The owner asked for neat version numbers, the way the industry does it, and a What's new that makes sense. Versions follow Semantic Versioning (docs/versions.md): the next is 1.0.0-beta.1 and production is 1.0.0. docs/changelog.md is the one place release notes are written, and the website and GitHub releases are made from it, so they can't disagree. The number is suggested from the changelog's groups rather than from pull request labels, which would be a second place to keep in step. The website's hidden dashboard was removed at the owner's ask: keeping it up cost more than it gave.

## 14 December 2026: the production plan goes first (production-plan.md)

After setting the apps up on a friend's PC, the owner judged them not ready even for beta. The bar is now a production app like Elgato's Stream Deck app or Touch Portal. Testing, fixing, the rule that normal mode changes nothing, and the production bar go together, one area at a time, starting with install and first run on a clean PC and phone; then the gap list against other deck apps, shown to the owner before anything new is built; then a release build. The owner's test sittings, the release key and the signed installer stay theirs.

## 13 December 2026: an old pairing secret is sealed, not dropped (plan 5.24)

The quality plan said old plain secrets would not be moved over, since 8.8's new signing key removes every install once anyway. 8.8 waits for the owner, so 0.75.0 would have made every phone pair again for nothing. Instead the first open seals the old secret in the Android Keystore and removes the plain copy: no new pairing, and nothing is ever stored plain again.

## 13 December 2026: a click on a key runs it; its editor only in Edit deck

The owner: "when I click normally on a key it doesn't do its task, it opens the edit menu; only in edit mode should it show the edit menu." In the Deck page's Normal view a click now runs the key, as the Upright and Sideways views and a phone already did (replacing "each one a click from its editor", 11 Dec). Fixed the same day: a dragged key stuck half-way, and a sound's new name jumping back while typing. Both came from each redraw (every few seconds while OBS or a phone reports something) making a new list, which remade the keys and the name boxes on screen; the lists now change in place (`pc/app/tests/redraw.rs`). A drag the window takes away (Alt+Tab, a pop-up) now ends too. In Edit deck, a key dragged down below the keys is pinned to the phone's bar.

## 13 December 2026: Kick chat follows Kick's own key; YouTube takes every channel link

A friend of the owner went live on Kick and YouTube and the phone's Chat stayed on "Waiting for chat". **Kick:** Kick changed the key of its chat feed, and its old key now gets "App key not in this cluster", so the phone connected, was turned away and tried again forever. The phone now asks Kick which chat feed and key to use (`web.kick.com/api/v1/realtime/channels/<id>/chat/connection`, the same question Kick's own page asks, no account), keeps the new key (`34bf7a0ff419a2a775b9`) in case that question fails, and asks again whenever Kick turns it away. Tested on a live Kick channel: messages arrived. **YouTube:** the phone's reader worked on a live channel, but the phone silently dropped channel links it didn't know: `youtube.com/channel/UC…`, a bare channel id from YouTube Studio, `/c/` and `/user/` links, and a name typed with a space. All are read now. Chat still goes from those sites to the phone only.

## 13 December 2026: the quality plan goes first (quality-plan.md)

The rating of both apps (PC 4.1, phone 3.7 out of 10) found them well built but barely proven on real hardware. The owner said yes to the quality plan: fixes that would spoil testing, a test report built into the app, then the owner's three short test sittings, then tests, weak screens and code splits. The night list's new features wait until stage C is done. Taken with it: YouTube and Kick chat stay, marked "may stop working" (W1); the signed installer stays a stage 3 wait (W3); Mic Guard with OBS closed keeps its limit rather than opening the mic itself, which would show Windows' mic-in-use icon all day (W4). "V:" on vertical keys and words off on phone keys stay, as the owner chose.

## 12 December 2026: Imarjja makes it, and the phone app's own id (plan 8.7)

The owner works under **Imarjja**, the organisation shown as the maker: About on the PC ("by Imarjja"), the website's footer and Windows' list of installed apps. The owner's own name is never shown. The phone app's id becomes `com.imarjja.krezcontrol` (was `dev.projectcontrol.deck`; Android ids allow no dash). Both live in `product.toml` (`PUBLISHER`, `APP_ID`). The new id installs beside the old phone app, so the old one is uninstalled and the phone paired again once. The Windows installer keeps its AppId, so the PC app updates in place. Kotlin package names inside the code stay.

## 12 December 2026: the fresh orange is the accent (plan 6.72)

The owner: the theme still used the old orange. Orange's accent is now `#F7931E`, the fresh orange its main buttons already had (was `#BF4A0B`), on the PC, the phone and the website, with links `#FFB870`. White doesn't read on it (2.1 to 1), so marks and words on a solid accent are near-black `#17110A` wherever white falls under 4.5 to 1. The other accents stay as they are until the owner picks fresh ones.

## 12 December 2026: what the research of the 12 Dec list decided

The details are in [plan-12-dec.md](plan-12-dec.md). Live has two meanings: any stream on (the chip, Mic Guard, the recap, marks, decks that come up while live) and one stream on (a scene key's On air mark); streams and their figures come from OBS's list of outputs, which covers Aitum Vertical, Multistream and Stream Suite. Meld Studio has a way in on this laptop (a WebSocket at port 13376), which reverses 9.6's "no public local API"; XSplit and TikTok LIVE Studio stay shortcut keys only. Pins on the phone's bar become links on the PC, as they already are on the phone. Panic's list shows its two groups (at once with Undo, then one by one), the way it runs. A file dropped from Explorer goes to the page, as Windows gives no position. Moving keys on the phone stays out (arranging is a PC job, 11 December). No Mic Guard templates: its slider with Try it does that job.

## 11 December 2026: eight modules, and the price direction (plan 6.35)

The product is eight modules: Core and Safety always on, and Streaming, Sounds, Gaming, Work and meetings, Editing and Everyday to switch on or off (first run, Settings › Your setup › Modules). A module off only hides; it never deletes data and never cuts the link to OBS (Panic's safe scene and Mic Guard through OBS are Safety). Older settings files load with every module on, so nothing hides that was shown before. **Price direction (owner):** free during the beta; later a free core plus a paid subscription, with Core and Safety free forever. The details wait until after the beta: the website says "Free during the beta" and never a price.

## 11 December 2026: the repository is public

The owner made `project-control` public on GitHub. What it changes: GitHub Actions is free for a public repository, so the checks and the release (plan 8.1) run again; the billing block is gone. Checks still run only on pull requests into `main`, and releases still go out in batches (owner, 28 November and 10 December). What it does not change: there is no licence file, so the code can be read but not reused (all rights reserved); the open-source decision above (GPL or fair-source) is still open, and until it is made there are still no GPL or LGPL packages. Known and accepted: the Android test builds' signing key (`phone/test-signing.p12`) is a throwaway, now public, so a Google Play build must use a separate secret key that never enters the repository (as decided before); the Studio files are encrypted with the owner's passphrase, so that passphrase must be long. No tokens or private keys are in the code or its history (checked 11 December). The owner asked for no personal information in it: examples use the made-up name Riya, and the owner's email is in no file or commit (commits use GitHub's private address). Older commits still hold the owner's first name in a few examples; Git history is left as it is, since rewriting it would break every link and pull request. The GitHub user name in the repository's own address stays: the scripts need it to reach the releases. The Studio is built from `docs/` and `site/studio/`, which anyone can now read on GitHub: its passphrase hides it on the website only, so nothing private goes in either folder.

## 11 December 2026: What happened on Home only (plan 6.14)

The owner: the log isn't wanted on the Deck page. It left the Deck page and its Panels menu; Home keeps it. The Deck page starts with the Mic panel; Sounds and Before you go live can still be added.

## 11 December 2026: one ⋯ on every tab (plan 6.13)

The owner: the pencil showed only on the chosen tab, and renaming opened a second row of boxes. Now every tab in Edit deck has its own ⋯ button, always there, holding what that tab can do: Rename, Move left, Move right, Hide on phones (Sounds, Chat) and Remove. Rename turns the tab's name into a text box in place (Enter or leaving it keeps it), the way file managers rename. One button per tab instead of three small arrows and icons keeps the bar short and every action named; screen readers hear each by name.

## 11 December 2026: a calmer Deck page (plan 6.12)

The owner, testing 0.67.0: Work now isn't needed on the Deck page, and Comes up by itself takes too much room above the keys. Work now left (the top bar already shows the phones, and the deck's name is on the page); Live now stays while live, with OBS's numbers. Comes up by itself is one line in Edit deck saying On or Off, with Set up opening the rest; few people use it, the keys come first.

## 11 December 2026: no Linux checks on GitHub

The owner asked to drop GitHub's "PC app (Linux checks)" job. The same checks (cargo fmt, clippy and tests) run on every change before it merges into `develop` (`npm run ship`), so GitHub was repeating them. GitHub keeps the Windows build (Setup.exe, the app starts), the phone app and the website. To bring it back, restore the `pc` job in `.github/workflows/apps.yml` from Git history.

## 11 December 2026: the profile picture (plan 5.3)

The owner: "do all things"; 5.3 waited on where the picture lives and how big it is. Decided: it is picked on the PC only (Settings › Profile, PNG or JPEG), made 96 px a side and kept in the app's own `pictures` folder, the same way as key pictures (module 71), and named in the deck file as `picture:<id>`, never a path. Phones get it as a key picture, once, and draw it round, 40 dp beside the deck's name (32 on its side). With no picture they show the first letter of the name in the person's colour; with no name, nothing. One picture for every phone, set in one place; it never leaves the PC and its phones. Why not on the phone: the phone would need the photo library permission and would have to send the picture up to the PC, and a phone may never change what the PC keeps for other phones.

## 11 December 2026: the website's home page, shorter (plan 3.3 to 3.6)

The owner: "do all things". The home page on a phone had 11 parts and was 14,200 px tall. Three parts repeated others and left: Who it's for (now on Docs home), Why trust it (now Our promises on the Privacy page, with one Quick answer pointing there) and the laptop app's tabs (the hero already shows the PC app, the guide has its pictures). Seven parts stay. The changes reach the website with the next release to `main`, as phase 3 always meant to.

## 11 December 2026: docks and more settings, in four steps (plan 6.10, 5.8, 5.9, 6.11)

The owner: "lots of things we can give in additional settings or dock like right left bottom docks". Four steps, the biggest gain first:
- **PC, the Deck page's panels (6.10):** the page had about 700 px of empty space beside the phone picture. Panels fill it, like OBS Studio's docks: Mic, Sounds, What happened, Before you go live. Beside the phone or under it, never on the left, where the sidebar is. Mic and What happened show at first. They reuse Home's cards, so nothing new is read; the Mic panel's level bar does redraw on the Deck page as levels arrive, and its cost is measured in try-the-app step 86.
- **Phone, the dock (5.8):** tools in the dock as well as keys; on its side the rail goes left or right. Upright the dock stays at the bottom: a side rail would push three keys across under the 96 dp minimum. The dock never runs past the screen: its buttons shrink to 44 dp at the least, and when even that doesn't fit, the dock's tools leave first, then pinned keys; the mic, Undo and Panic always stay. Tools follow the tabs the phone shows, so a Sounds or Chat tab hidden on the PC or on the phone takes its tool with it.
- **Phone, the Look sheet in sections (5.9)** and **PC, Settings with the common ones first (6.11):** the rarely changed settings move under a header or a fold, still reached by Jump to and Find anything.

## 11 December 2026: rounded icons (plan 4.14)

The owner: "all icons should not have sharp edges, rounded in nature". Every corner where two straight lines meet inside an icon is curved (radius 2 on the 24 grid, smaller on short lines), by `scripts/round-icons.mjs`, on the PC, the phone and the website alike. The script changes the drawn paths once; running it again changes nothing. The KreZ mark is a filled shape and stays as drawn.

## 11 December 2026: the phone preview turns with two tabs (plan 6.8)

The owner: "its simple give tab view or rotating btn". The Deck page's side panel of sentences about holding the phone is gone: two tabs above the phone picture, Upright and Sideways, turn it, with What Panic does beside them.

## 11 December 2026: clean code, the rest (plan 2.6)

Corners on the PC come from the theme or from the element's own size, never a raw number, with a new extra small corner (4) shared by all three apps for marks inside controls. Tones and kinds ("live", "page") stay as words: they travel between Slint, Rust and the phone as text, and an enum would only be turned back into words at each edge.

## 11 December 2026: apps on this PC or the home network (plan 9.7)

On the shape 9.6 built. **Elgato light:** its built-in HTTP API (port 9123, /elgato/lights, no sign-in): the key reads the light, changes it, and says the state the light answers with. One light for now. **Home Assistant:** its REST API (/api/services/<domain>/<service>, a long-lived token as Bearer, port 8123); the token stays in the PC's settings. A Home Assistant key is made on the PC only, never from a phone, because a service can reach doors and plugs. **VoiceMeeter:** its Remote API, VoicemeeterRemote64.dll from VoiceMeeter's own folder (free to use since March 2021, says VB-Audio); we never ship the file, and keys only read and set a channel's mute and gain, saying what VoiceMeeter reads back. **Spotify:** the music keys (play, next, previous) already control it, with no account. **Philips Hue:** waits: pairing needs the bridge's link button pressed during setup, and its current API (v2) is HTTPS only with a certificate many bridges sign themselves; that needs a pairing screen and certificate pinning, so it's a step of its own.

## 11 December 2026: other streaming apps, and one shape for every app (plan 9.6)

Other apps are reached the way each one's own docs give, never through an account or a cloud, and only on this PC or the home network (127.x, 10.x, 172.16-31.x, 192.168.x): a key can't be pointed at the internet. Where each app is, and any token, live in the PC's settings (`connections`) only: never in a key, a deck file or a phone, so a shared deck can't carry a token or point anywhere. Each app is one module of `pc/apps` (its requests and answers), over plain HTTP or a websocket with a 3-second limit, tested against a stand-in on 127.0.0.1. No new packages: tokio and tokio-tungstenite were already in the app. Keys say only what the app answered; they don't show on or off, because these apps don't tell us that the way OBS does.

- **vMix:** its HTTP web API (vMix Help, "HTTP Web API"): `/api/?Function=Name&Input=…&Value=…` on the web controller's address (Settings › Web, port 8088 at first); 500 when it can't. One key runs any function of its list.
- **Streamlabs Desktop:** its remote control API (Streamlabs Desktop API docs): JSON-RPC 2.0 over SockJS's plain websocket (`/api/websocket`, port 59650), `auth` to `TcpServerService` with the token first. Keys: scene (`ScenesService.getScenes`, `makeSceneActive`), stream (`StreamingService.toggleStreaming`, a long press on the phone), recording, replay. The docs site couldn't be opened from the build computer on 11 December 2026, so the method names follow the published docs as known then; the owner's test (try-the-app step 84) confirms them.
- **Meld Studio:** its site mentions an API but documents no local control; none until it does.

## 11 December 2026: more key types (plan 9.5)

**Counter, Stopwatch and Countdown** are keys of their own, counted by the PC and shown on the key through the words the break timer already uses, so phones needed no change. A long press resets a counter or stopwatch (unless the key has a long press job of its own). They start from 0 when the app restarts: nothing is saved, so a count can't go stale between streams. **App volume** changes one program's level or mute in Windows' mixer (its documented audio sessions), and says what Windows read back. **The sound output device** has no public Windows call to set it, so the key opens Windows 11's own list (win+ctrl+v) instead of using an undocumented one. **Close the window** presses alt+f4 and asks the phone for a long press, like leaving a call. Keys with three or more states wait for a need: two-way keys cover on and off.

## 11 December 2026: macros are steps, with no recorder (plan 9.4)

A macro is a key's steps, built in the editor: four new steps join keys together, text and wait. **Hold keys down** and **Let keys go** press and release keys on their own; any key still held when the steps end (done, failed or stopped by Panic) is let go, last first, so no key is ever left down. **Repeat the steps above** runs the steps since the last Repeat again, 2 to 20 times in all. **Only if a program…** checks the program in front, or any open program, by its file name (zoom.exe); if it isn't there the key stops quietly, as done. No recorder: the app never watches the keyboard. Like other key presses, these run on the laptop only and a phone can't make them.

## 11 December 2026: ready decks are deck files (plan 9.3)

The gallery's ready decks are deck files in `pc/app/gallery/` (the format Save to a file makes, with a heading and a line), built into the app by `build.rs`, so a new deck is a new file. They are read through the same checks as a deck file from anyone (fresh ids, known actions), and a test keeps out keys that start programs, open websites or files, or type: those stay the person's own. The starting decks that fill in OBS's scenes and mic stay in code (`templates.rs`).

## 11 December 2026: drag and drop on the PC (plan 7.1)

Keys, sound pads and routine steps move by drag and drop on the PC: the item is taken out and put back at the new place, and the others close up (`deck_core::order`), the way launchers and lists reorder. A drag starts after 8 px, so a click stays a click. Every move also has buttons (WCAG 2.2, 2.5.7: no task needs a drag). Not on the phone: the deck is arranged on the PC, and phones show the order the PC sends, never a guess.

## 11 December 2026: text roles, shapes and shared page parts (plan 2.6)

Words are styled by role, not by hand: ten roles on the PC (`PageTitle`, `Heading`, `Label`, `Hint`…, components in `parts.slint`) and eight on the phone (`TextRole`), listed in `tokens.json` and checked on both. 184 hand-styled texts on the PC and 69 on the phone moved onto them, and every phone card's corners onto `Shapes`. The website's four pages share one head and one brand component. The pictures came out the same, so nothing a user sees changed; a test fails if a PC screen spells a role out again.

## 11 December 2026: the KreZ mark and app icons (plan 4.12)


Redrawn the same day (owner: "logo should have orange colour and more pixelated, black orange"): a bold 13 by 9 pixel KZ (every stroke two pixels thick), amber orange `#F7931E` on black `#0C0C0E`. Orange (`#BF4A0B`, dark enough for white words) became the apps' default accent, with the Look tiles (System, AMOLED Black, Daylight, Graphite), ten accents and a Background glow switch (plan 4.15, 6.27, 6.28, 5.12). Later that day (owner: "not looking fresh"), Orange's main buttons became bright amber (`#FFA338` to `#F7931E`) with dark words (`#17110A`, 8:1 or more); white on the darker accent stays for switches and small marks.
A bold, geometric K whose upper arm sweeps like the top of a Z, white on black, drawn from scratch in the style of the owner's sample (a watermarked stock logo, used for its style only, never traced). One set of paths (`scripts/logo.mjs`) makes every icon: the website's favicon and app icons, the PC exe, window, tray and installer, and the Android launcher (adaptive with a monochrome layer, plus PNGs for Android 6 and 7). The PC window and the phone draw the same paths. The exe gets its icon at build time through winresource (MIT), with the product name and version from `product.toml` in its Properties (never the crate name `deck-app`); a Windows build without a resource compiler warns and carries on. A key-grid K (a 3x3 deck) was tried first and dropped: the owner asked for the sample's style. Sources and sizes: [docs/design/logo/README.md](design/logo/README.md).

## 11 December 2026: each phone keeps its own text size (plan 5.7)

The PC's Text size (90 to 120%, plan 6.9) is not sent to phones: each phone keeps its own, 100 to 200%, now an A to A slider in Look. A phone sits further away than the PC's screen and differs in size, and an old phone across a desk needs the bigger sizes the PC doesn't offer.

## 10 December 2026: one token list (plan 4.11)

- `docs/design/tokens.json` is the one list of spacing, corners, type sizes and motion for the PC app, the phone and the website; a test fails if any of them differs.
- One type scale, 12, 13, 14, 16, 18, 20, 24, 28 and 40: the in-between sizes (11.5, 12.5, 13.5, 14.5, 15, 17, 22, 26) moved to the nearest step, mostly up a little. Card titles and key names are 16 (were 15), section titles 18 (were 17).
- The website's quick motion is 120 ms like the apps (was 160 ms).
- Body text (the main and second words) is checked at WCAG AAA, 7:1; hints and status words stay at AA.

## 10 December 2026: the app's own top bar (plan 6.6)

- The window has no Windows title bar; the app's bar across the top holds the sidebar's fold button and the name, Find anything (moved from the sidebar), the on-air chip (moved from the sidebar), then minimise, maximise and close at Windows' own size (46 px wide, 48 tall; close turns Windows' red). The fold button left the bottom of the sidebar (6.3) for the bar; below 1100 px it opens the folded sidebar for a while.
- Windows still moves, snaps, maximises and resizes the window: the app answers Windows' hit test (WM_NCHITTEST) for the bar, as VS Code, Windows Terminal and Chromium do. The bar's empty space is the caption, the maximise button is Windows' maximise button (Snap layouts on Windows 11), and a 6 px band round the edge resizes. The decision is a tested function (`deck-system`'s `frame::hit`); the Windows part is a small subclass, type-checked for Windows here but first run on the laptop.
- Settings › The window › **Use Windows' title bar** brings Windows' own bar back, in case the app's bar misbehaves on some PC.

## 10 December 2026: three across upright, three rows on its side; the dock

The owner: "on vertical there should be 3 colums and on horizontal there should be 3 rows like that make square size", and "painc and mic btn should be in square and that should be in dock". On the phone, keys are square and sized from the screen: upright three across (four at Small), on its side three rows with as many across as fit. On its side that makes keys smaller than 96 dp on most phones, so the 96 dp floor for Large and Medium now applies upright only; on its side keys are at least 56 dp. The mic, pinned keys and Panic are equal squares in one rounded dock, centred under the keys (at the bottom of the right edge on its side); the PC's Deck page draws the bar the same way. This replaces the entry below on Panic's size.

## 10 December 2026: square keys, and Panic two squares wide

The owner: "use square key what is this wired shape and also that panic btn what is that long". Keys on the phone and the PC are square, like an icon pack: on the phone they grow to fill the page only until they are square (before, up to 1.6 times taller than wide); on the PC they are 120 px squares (before, 150 by 112). Panic is two squares at the end of the phone's bar (the bottom of the rail on its side) and on the Deck page's bar, not a bar filling all the room left. Polish matters as much as features.

## 10 December 2026: a wish during work is one Inbox row, nothing more

- **Owner (said twice): "you stop your current work and start on what I'm saying."** A wish that arrives mid-step gets one Inbox row in `docs/plan.md` with the plan item it belongs to, and no research or code until the plan reaches it. The step in hand is finished and shipped first (CLAUDE.md, plan rule).
- **Owner: "do it one step at a time."** Big items ship in small parts, each with checks, pictures and its plan row.

## 10 December 2026: a control deck for everything; OBS is one app

- **Owner: "OBS isn't the primary thing; streaming isn't primary either. This is a controlling app: work, editing, streaming, gaming, fun; all types of keys, macros, proper templates, many apps, the way people use them worldwide."** Plan phase 9 (9.1 to 9.7), after the new look (phase 4). Much is already built (meetings, editing shortcuts, presenting, Discord, Slack, media, apps, multi-step keys); what's missing is that the PC app's Home and Deck pages lead with OBS. 9.2 changes that and the product's words.
- Macros are built step by step in the editor, never recorded: the app never watches the keyboard (CLAUDE.md, privacy).
- Safety (Panic, Mic Guard, the check before live) stays free and stays where streaming is used.

## 10 December 2026: a Later list; Hindi waits

- **Owner: "the Hindi thing is not important; mention everything we're not doing today but will do in future; focus on development, credits, quality and quantity."** `docs/plan.md` has a **Later** section (L.1 to L.5): Hindi for new words and its check, other platforms, pricing and accounts, the open decisions, an OBS plugin. Today's Hindi stays on the phone; a word with no translation already shows in English, so new screens need no Hindi work.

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

- **Look › This phone** on the phone: Buzz when a tap works, Lock to upright, Hide the phone's bars, Keep the screen on (While connected, the first choice and what the app always did; While live; Phone's setting) and Dim after a minute without a tap. Kept on the phone only, and kept when it unpairs.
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
- **Kept on this PC only**, one file per stream in the app's folder (`streams/`). OBS closing mid-stream ends nothing; only OBS saying the stream stopped does. (17 Dec, owner: the old stream's history went at the next stream, since 7 days drops a weekly streamer's last stream. Now the newest 100 are kept, however old.)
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

- **Owner, 4 December 2026: "go ahead with all things … we want all in".** Everything in `remaining.md` (removed 10 December 2026, when all of it was built; Git keeps it) is built in batches, each released to `main` when it is checked. This one brings back the first Python app's features that the decks still stored but never used.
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
