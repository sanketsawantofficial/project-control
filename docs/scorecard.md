# Scorecard: how good each part is, and what is left

From the second hand test of 1.0.0-beta.11 (23 and 24 December 2026, plan 4.47), scored on the code in `develop` after its fixes. The owner's bar for the launch is 10 out of 10. Each score is only for what was seen working on test computers (Windows and Linux with real OBS, an Android emulator, real browsers). Where only a real laptop, phone or stream can show it, it says **not measured**: such a part can't pass 9 here.

## The scores

### PC app

| Part | Score | Proof | What would raise it most |
| --- | --- | --- | --- |
| First setup | 9 | Done with the mouse and with the keyboard alone, with OBS and without; a phone that pairs opens on keys at once | Ten beginners: 8 of 10 make their first key within 3 minutes |
| Pairing | 9 | QR code, six digits, a wrong code, a phone set up again, a PC set up again | The camera of a real old phone |
| Connection | 9 | Back in 1 to 6 s after Wi-Fi off, a sleeping PC, OBS restarted, a new address; 3 hours live: 116 taps, none lost, no drop | The owner's Wi-Fi and laptop lid (steps 207 and 208) |
| Going live | 8 | Went live on Windows from Home: the check before, the time, bitrate and frames as OBS itself shows them, Panic and Undo while live, and an end that asks first | A real stream to Twitch or YouTube; **not measured** |
| Panic | 9 | One key hides the scene, mutes every mic and stops the replay; Undo puts all back; the phone, the PC and Ctrl+Alt+P | A real evening with it |
| Edit deck | 8 | Adding, naming, moving, folders and Undo by mouse and keyboard | Watching real people use it |
| Looks | 9 | 45 screens in four looks and at 120% text, none cut or crossing | The owner's own eye on the laptop |
| Words | 8 | 1,109 texts on one table, none breaks the word rules | Hindi on the PC: only the phone has it |
| Accessibility | 9 | Windows' screen reader hears each button's name once; every page by keyboard alone, also after a pop-up closes; text up to 150%, seen on all 91 pictures | Someone with weak sight using it for an evening |
| Speed and load | 9 | 62 MB of memory and 0.2% of the processor on Windows, open or minimised; 3 hours live without growing | A tap under 150 ms with a game running; **not measured** |
| Installing | 7 | Installs, updates and removes cleanly on Windows | A signed installer: Windows still warns "Windows protected your PC" |

### Phone app

| Part | Score | Proof | What would raise it most |
| --- | --- | --- | --- |
| Pairing | 9 | See above; it says what to do when the camera is refused | A real old phone |
| The deck | 9 | A tap reaches OBS in 0.1 to 0.2 s; opens on the last deck at once | The feel of it on a real phone; **not measured** |
| Connection | 9 | See above; with 3 in 10 packets lost it stays on | The owner's Wi-Fi |
| With the app closed | 9 | Widgets 0.35 to 0.7 s, tiles 0.9 s, the watch too | A real watch and a phone that saves battery hard; **not measured** |
| Looks | 9 | 24 screens, upright and on their side, down to 320 × 568, three looks | The owner's own eye |
| Words and Hindi | 8 | 545 texts, each with its Hindi | A Hindi speaker reading all of them |
| Accessibility | 9 | Android's screen reader on the deck, Panic and its answers; 200% text | A blind user's evening with it |
| Old phones | 8 | Android 6 at 480 × 800 starts in 0.6 s | A real old phone after a week of use |
| In a web browser (iPhone, iPad, a second computer) | 8 | Paired in Chrome on Windows; live numbers, the mic's state in words, three keys across from 320 to 430 wide, 44-point buttons | A real iPhone and iPad; **not measured** |
| Battery | **not measured** | | Step 208 on the owner's phone |

### Website

| Part | Score | Proof | What would raise it most |
| --- | --- | --- | --- |
| First look | 9 | Whole first screen at laptop and phone sizes; nothing crosses on 36 pages, with movement on and off | Ten strangers saying what it does after 5 seconds |
| Help pages | 8 | Every page read; the search finds by what people call things | Short films of the main jobs |
| Speed | 9 | First view in 0.9 s on slow 4G and 1.7 s on 3G, on a slow phone; 180 KB | Nothing worth the work |
| Accessibility | 9 | No fault in an automatic check of 36 pages; keyboard; less movement respected | A screen reader user |

### Code

| Part | Score | Proof | What would raise it most |
| --- | --- | --- | --- |
| Tests | 9 | About 1,000 tests of the PC app, 348 of the phone app and 206 checks of code and words run with every change; the connection on a real Android system every week, once this is in `main` | Tests on a real old phone, a real watch and a real iPhone |
| Safety | 9 | TLS with a pinned key, tickets that expire, limits on callers and messages, no known hole in any library (weekly check) | Someone outside trying to break it |
| Shape | 8 | Clean checks, no copied blocks of note; the four largest files split by subject, the largest now 2,500 lines | The Settings page as one file for each category |
| Releases | 8 | Every version has its notes, tag and checked sizes; a website fix can go out by itself | A signed installer, a signed store build |

## What was wrong, worst first

All fixed in `develop` unless it says open.

1. **The phone app closed by itself for good** after the PC app was closed or the PC got a new address. Gain: nobody loses their phone deck on a stream.
2. **"Mute every mic" left the stream's mic on** when OBS listens to another mic than Windows does, and the key said "Mic muted for every app". Where it is the same mic, every screen still said "Mic on". Gain: muted means muted, on the break and after the stream.
3. **A phone that vanished stayed "connected"** on the PC for minutes. Gain: what the PC says is true.
4. **Setup couldn't be finished with the keyboard**, and Tab skipped most of the app. Gain: it works without a mouse.
5. **Widgets, tiles and the watch did nothing with the app closed.** Gain: Panic from the lock screen works.
6. **Setup without OBS, or skipped, left an empty phone.** Gain: keys from the first minute.
7. **A setting changed while Edit deck was open went back** when the deck next saved; so did everything changed during a stream, when Edit deck was closed while live. Gain: what you set stays set.
8. **The website's headline lay over its text** on a small laptop, and without animations the page lost its pictures. Gain: the first thing a visitor sees is right.
9. **The phone was empty during setup** until the last step.
10. **Stats warned all evening** about frames OBS missed before the stream.
11. **Each key's name was read twice** by Android's screen reader.
12. **A mic added to a scene in OBS wasn't seen**: the app said OBS has no mic, and Mic Guard, Panic and the mic button missed it. Gain: the mic is guarded however OBS was set up.
13. **One click or Enter on the PC ended the stream**, though the phone makes you hold that key. Gain: a slip never ends a show.
14. **The keyboard did nothing after a pop-up closed**, until a click in the window.
15. **Number keys showed no number in the web browser deck.** Gain: iPhone users see time live and dropped frames too.
16. **A Home Assistant key with a mistyped name said it worked.**
17. **A change on the PC was lost from the file** when a phone switched decks at that moment: the test for it failed on the old code each time. Also, Settings lost your place when something changed.
18. **In the Daylight look small keys had no edges**, white on white: the picture of your deck, made for posting, was only words. Gain: a picture worth posting.
19. Smaller: names cut at the edge, two names for one page, no way to start the show plan on the PC, the footer's words crossing at 320 px, a dark flash at the phone app's start, the Open buttons in Modules out of line, and some fifty more.

## What could be better, most useful first

1. **Sign the Windows installer.** Windows stops warning people away at the very first step. Costs money each year; the owner decides. Small work.
2. **Ten beginners and ten streamers try it**, before the launch: first key within 3 minutes, 3 hours with no lost phone. Finds what no test computer can.
3. **Hindi on the PC app.** The phone speaks it; the PC's 1,109 texts don't. Large.
4. **Short films in the help pages** for the five main jobs. Medium.
5. **The phone says how much battery an evening took.** Small, after it's measured.

Built from this list already: text on the PC up to 150%, starting at Windows' own text size.

Not worth it now: another redesign, or more keys.

## The code, most useful first

Done in this round: the connection is tested every week by itself, on a real Android system and the real link (Wi-Fi off, PC asleep, a new address, ten minutes on the deck): the worst fault of beta.11 would have failed there. Random nonsense from a phone (500 messages at once) and thousands of damaged deck, stream and calendar files; the calendar failed on an odd letter and is fixed. Both now run with every change. The four largest files (`hub.rs`, `engine.rs`, `settings.slint`, `app.slint`, 3,500 to 4,700 lines each) are split by subject, so a change touches less.

1. **The Settings page as one file for each category**: it is the largest file left. Gain: changes break less. Medium; no user sees it.
2. **The libraries stay as they are**: checked 22 December, none has a known hole, and no swap would gain a user anything.
