# What's new

Every version of the apps, newest first. The website's What's new and each GitHub release are made from this file, so this is the one place to write it. How versions are numbered and released: [versions.md](versions.md).

How to write an entry:

- Add it under **Unreleased** in the same pull request as the change. At release, Unreleased becomes the new version with its date.
- One point per change a person would notice: what they can now do, or what no longer goes wrong. "Keys can show a moving GIF", not "GIF decoder added".
- Plain words, a short sentence each. No plan numbers, file names, code or test changes. Merge small related fixes into one point, and leave out what nobody would notice.
- Three groups, in this order, each only when it has points: **New** (something you couldn't do before), **Improved** (something that works better), **Fixed** (something that went wrong and doesn't any more).

## Unreleased

### New

- Join my next call: one key opens the next Zoom, Teams, Meet, Webex or Whereby call from your calendar. Add your calendar's link in Settings › Other apps.
- Mic Guard warns you while you're live when your mic is so loud that it may crackle.

### Improved

- Fewer keys to look through: the Call keys do what 15 separate Teams, Zoom and Google Meet keys did. Keys already on your decks keep working.
- Type Zoom, Teams or Google Meet in Add a key, and the Call keys come up.
- The Meetings and Presenting decks take the place of the Zoom, Teams, Google Meet and PowerPoint ones. Decks you already made stay as they are.
- A new Meetings deck comes up by itself with Zoom or Teams, and has a key that puts In a meeting on your desk sign phone.
- Tablet: the Call keys show beside your other keys, under Work.

### Fixed

- The Call key for chat opens Google Meet's chat. It opened this app's own chat window instead.
- PC: your whole calendar is read. A long one was cut off, so Tomorrow and the next call could miss meetings.
- A Mic Guard warning goes when you close OBS or turn Mic Guard off. It could stay on the screen.
- PC: Stats took an open web browser for a call, and opened on Meetings.
- In Add a key, hang up, pick up and TV find their keys.
- Phone: Open a call app, on a dimmed key, is in Hindi too.

## 1.0.0-beta.12 · 24 December 2026

### New

- Keys that show how busy your PC is: Processor, Graphics card and Memory, live on the phone. Find them in Edit deck under This PC.
- PC: the whole app works with the keyboard alone: Tab reaches every tile, tab, key and choice, a ring shows where you are, and Enter or Space presses it.
- PC: words up to 150% for weak eyes, under Settings › Look and feel › Text size. The app starts as big as Windows' own text size.
- PC: start your show plan, go to its next part and stop it on the Show plan page. Before, that took a key or a phone.
- PC: setup makes a deck for each thing you pick, before your phone pairs, so the phone opens on your keys at once.
- Phone: home screen widgets, Quick Settings tiles and the watch work with the app closed: a press reaches the PC first.
- Phone: the widgets show what they look like in the phone's widget list.
- Website: with animations off on your PC or phone, Turn movement on starts it here, and Movement off at the foot of every page stops it.
- Keys for the call you're in: one set of mute, camera, hand, share, chat and leave keys works in Zoom, Google Meet, Teams and Discord.
- Keys for the browser and YouTube: tabs, captions, speed, and 10 seconds back or on.
- Keys for VS Code and Cursor: run, stop, terminal, find and tidy the code.
- Keys that sleep, restart or shut down the PC. You hold them, and they never work while you're live or recording.
- Hold a shortcut: the keys stay down while you hold the key, for push to talk in Discord or a game.
- Set a volume: OBS, the PC or one app goes to the same level every time.
- Back to the last scene, Use a transition, Take a picture of the stream, Play a video or sound source, Refresh a browser source, and Change text on stream.
- Replay buffer on/off, so Save a clip always has something to save.
- Clips and recordings of a game without OBS, with Windows' own Game Bar.
- Keys that play a sound from your sound board, or a random one, and a key that stops them all.
- Pick at random: dice, a coin, or a name from your list, shown on the key.
- A clock on a key, and a key that switches to another deck.
- Show a message: your words on every phone and in a pop-up on the PC.
- Keys for the Magnifier, live captions, voice typing and Narrator, with a ready deck called Easy access.
- Five ready decks: Recording videos, Study, Coding, Browser and YouTube, and Games and scores. Also one for vMix.
- Routines can start every so many minutes, when a program closes, when recording starts or stops, or when a scene goes on air.
- Eight ready-made routines, like a stretch reminder every hour.

### Improved

- Phone: the app opens on your deck at once, dimmed until the PC answers, instead of a waiting page.
- Phone: when the PC drops out, the deck stays on screen while the phone looks for it, and it's back sooner.
- Phone: Android's screen reader says each key's name once, which page you're on, and what Panic did as it happens.
- Phone: the row of pages starts with a whole name, and names fade at the edge instead of being cut.
- Phone: in the list view, each key says its state at the end of its row.
- Phone: after your PC was set up again, the phone says so in plain words and offers to pair.
- Watch: when it can't reach your PC or phone, it says so in the middle of the screen, with Try again.
- Watch: when you talk while muted, the button to unmute comes right under the warning.
- PC: setup says once that OBS is ready, with your scenes and mic, and goes on with Enter.
- PC: one name per page in Settings, and the look's preview sits beside its choices.
- PC: with the keyboard, Tab starts at a new page's own first button, and at the setting you found with Ctrl+K, not at the sidebar again.
- PC: End stream is on Home while you're live, and it asks first.
- PC: a key you hold on the phone, like End stream, asks first when you click it on the PC. Before, one click or Enter ended the stream.
- PC: a new number key is named for what it shows, like Memory.
- Browser deck: three keys across on most iPhones, the mic's key says Muted or On, and Large makes the words bigger too.
- PC: in Add a key, Enter takes the first match, and pressing Add a key again starts a new search.
- PC: a screen reader hears each button's name once.
- Website: with animations off, each hour of "one day" shows the phone and the PC as they are at that moment, instead of words alone.
- Website: on a low laptop window the whole first screen fits, down to the Panic key.
- Website: tables, the pages on a narrow phone and What's new are shorter and easier to read.
- Finding a key works with everyday words: "clip that", "turn off my PC", "bigger text".
- The Meetings deck has one page of call keys, not the same keys on three pages.
- The Editing deck has a page for each editor on your PC.
- The Gaming deck's clips work without OBS too.
- A deck made for one app comes up by itself when you use that app. You can turn this off when you add the deck.
- Close that app and the deck you had comes back.
- Opening a program never takes your live deck away while you stream.
- Good night stops the music too.
- A filter key can turn its filter on, off, or switch it.

### Fixed

- Phone: when the PC is on a cable and on Wi-Fi at once, the phone tries both addresses, and next time first the one that answered.
- PC: a setting changed, or a deck a phone switched to, while Edit deck was open no longer goes back when the deck saves.
- Phone: the app closed by itself, every time, once the PC's address was of the newer kind (IPv6), and only clearing its data helped.
- PC: a phone that left without a goodbye was shown as connected for minutes.
- PC: skipping setup left an empty deck. Now there's a ready one.
- PC: setup without OBS opened the phone on an empty page.
- Stats: frames OBS missed before you went live no longer count against the stream, so a slow start of OBS doesn't warn all evening.
- A mic you added to a scene in OBS, not in its audio settings, is found. Before, the app said OBS has no mic.
- PC: after a pop-up closed, the keyboard did nothing until you clicked in the window. Now Ctrl+K and the rest go on working.
- Mute every mic missed OBS's mic when it isn't the one Windows uses, and nothing on screen said so. Now every mic is muted, in Windows and in OBS.
- Turning your mic on again, on the phone, the PC or in OBS, turns it on in Windows too. Undo after Panic does the same.
- PC: a button that is only a picture, like a bin, says its name to a screen reader.
- PC: a routine's name, and a message about what went wrong, are no longer cut off at the end.
- PC: a first-time tip no longer lies over a message at the bottom of the window.
- PC: in the Daylight look, small keys on a white card have an edge: in the picture of your deck, on Home and in Look and feel.
- PC: in Settings › Modules, each Open button sits beside its switch.
- PC: Windows' window for opening or saving a file stays in front of the app; one click could put it behind, out of sight.
- PC: Find anything took you to a setting only the first time. Now it does every time.
- PC: an odd letter in a calendar's times could stop your meetings from showing.
- PC: a stream that runs past midnight says the time it started, not "Yesterday".
- PC: a Home Assistant key with a mistyped name said it worked. Now it says Home Assistant has no such thing.
- PC: two changes at the same moment, like a phone switching decks while you change a setting, could undo one another. Now both stay.
- PC: Settings lost the keyboard's place, or a name half typed, when something changed on the page.
- Website: on a laptop with a small screen the headline was printed over the line under it.
- Website: at the foot of the page on a narrow phone, the version was printed over the maker's name.
- Both apps and the website: the Christmas hat sits on the logo's corner, tilted, at every size.
- Website: on a narrow phone, KreZ Control in the top bar stays close together and lines up with the logo.
- PC: Hold keys down works with Shift, or with Ctrl and Alt together.
- PC: a shortcut key presses the right keys in games that read the keyboard directly.
- PC: the filter list shows filters, not sources, and the vertical stream's list shows its own scenes.
- PC: the desk sign and Notes work as a step in a key and in a routine.
- Browser deck: keys with a live number, like time live, show it. Before, they showed only their name.
- Browser deck: keys work again. Before, each press said "The deck changed".
- Browser deck: Push to talk works, and a held key always lets go when you do.
- Browser deck: words on keys no longer stay when they are out of date.

## 1.0.0-beta.11 · 23 December 2026

### New

- PC: setup shows where to get the Android app, with the steps to pair, so nobody has to search for it.
- PC: Find anything (Ctrl+K) finds settings too, by their name or by what people call them, and takes you to the row.
- PC: after Panic, the Deck page has an Undo Panic button right above the keys.
- PC: a show plan's ready-made starts pick the scenes in your OBS that match.
- PC: Edit deck starts simple. More tools brings back the rest: keys for the tablet, watch and mini deck, several keys at once, holds, second taps and shortcuts.
- Browser deck: buttons for the mic and Undo, and it says what Panic did.

### Improved

- PC: when setup can hide your stream, Panic's first steps are set for you, so Panic works from the first minute.
- Phone: Levels is a page of its own. Tap any page's name to go back to your keys.
- Phone: Preview, Plan, Levels and Stats show their names under their pictures.
- Phone: in Daylight, the choices you can pick have an outline.
- Phone: Large keys are two across, with bigger pictures and names.
- Phone: after Panic, or the check before going live, you're back on the page you were on.
- Phone: the app asks about notifications once your deck is open, not when you go live.
- Phone: it speaks Hindi by itself when the phone is set to Hindi.
- PC: when OBS says no, the app says what to do, for example how to turn on the replay buffer.
- PC: Home's checks stand in two equal columns, and setup says to pick at least one when Next is grey.
- PC: the keys for Pause recording and Studio Mode show when they are on.
- PC: backups show the time on your own clock, and a long sound name ends in dots.
- PC: uninstalling says where your decks and settings are kept, and how to remove them.
- Website: on a phone, the download comes before the keys to try.

### Fixed

- PC: Download opens the website. In beta.10 it closes the app, so get this version from the website yourself.
- PC: What's new, Guide, More on the website, Start with Windows, Open Windows settings and Into my mic no longer close the app.
- PC: after setup, Panic hides your scene and the phone shows its Panic button.
- PC: the Scenes page fills with your scenes in the first setup.
- PC: the mini deck keeps Panic whole beside a long scene name, and no longer shows an old Windows title bar.
- PC: you can pick from every list with the arrow keys and Enter.
- PC: Delete removes the key you picked, not a letter of its name.
- PC: a key's new name keeps every letter you type, and one that is too long is cut at 40 letters instead of lost.
- PC: a new deck opens on the first click of a template.
- PC: a broken sound file is refused, and picking several files adds them all.
- PC: Home says so when OBS is skipping frames, and Add a phone says when your phone has paired.
- PC: the Deck page's mic button shows when the mic is muted, and Pause recording says when OBS can't pause, or isn't recording.
- PC: tips and the search box no longer cover buttons or titles, and Add a step never opens an empty list.
- PC: the chosen deck stays in view when you have many, with arrows to the rest.
- Phone: Levels no longer covers your keys.
- Phone: turned on its side, the Yes for undoing Panic is always on the screen.
- Phone: when the camera isn't allowed, it says how to allow it, and lets you pair without it.
- Phone: a pairing code that was already used says so, instead of "The PC app closed".
- Phone: paired while the PC is still in setup, it says your keys are on their way instead of showing tips over an empty page.
- Phone: Save a clip, Go live, End stream and Mark show their names, and a long message from the PC shows whole.
- Both apps: at the largest text, names on keys no longer break in the middle of a word.
- Website: a pairing code scanned with the phone's own camera opens a page that says what to do.
- Website: search puts the best match first, and Enter opens it.

## 1.0.0-beta.10 · 22 December 2026

### New

- Website: a new look on every page.
- Website: press the deck on the home page and the PC beside it answers. Then scroll through one day, from the morning call to good night.
- Website: the wall of 221 keys shows each thing one key can do, by group, with the apps it knows by name.
- Website: a Decks page, with every ready deck and its keys, the modules you switch on or off, and every screen your deck runs on.
- Website: Install this website, at the foot of each page, puts it on your PC or phone like an app. The guide, the docs and their pictures then all open offline.
- PC: Go live sits on Home, right under the checks. While something is left to fix, it asks first.
- PC: ready-made keys that do several things: Be right back, Clip and mark, Clear my desk and Good night.
- PC: pick several sounds, routines or phones with Select (or Ctrl+click), then change or remove them together.
- PC: All your decks, in a deck's ⋯ in Edit deck, lists every deck to move, or to remove several at once.
- PC: drag a sound file from its folder onto the window to add it.
- PC: Panic has three ready-made starts: Hide everything, Only mute and Only the scene.
- PC: while its window is hidden, OBS is closed and no phone is connected, the app rests, with the green leaf in Task Manager. It wakes at once.
- Both apps: Report a problem asks what you did and what happened, and makes a report for you to copy or share. Nothing is sent by itself.
- PC: a removed sound or routine comes back with Undo, for 10 seconds.
- Phone: in Settings › Dock, pick what Panic and the other buttons show: icon and text, text only or icon only. Panic starts with both.
- PC: drag a key onto the middle of a folder to put it inside.

### Improved

- Both apps: whatever you've chosen is white with a tick, orange is kept for the one main button, and Remove always has a red outline.
- PC: every time follows your PC's own clock, 9:30 PM or 21:30, and a time box takes either.
- PC: the bar at the top says on air and for how long, whether your mic is on, and how much of your stream arrives, on every page. Off air it says how OBS is.
- PC: the Deck page shows a line about your stream only when something needs a look.
- PC: on the Deck page your decks sit beside the title, the phone's other tabs are under More, and the keys grow with the window.
- PC: the first start is a full page: your choices on the left, and beside them your phone, which changes with each pick.
- PC: adding a key starts with the last actions you picked.
- PC: a routine saves itself as you make it, with Undo. A new one can start from a ready-made routine, one that mutes every mic among them.
- PC: in Settings › Other apps, each app has Test, and its answer shows right under it.
- PC: every item in Settings has its own Help, with ? or F1. About is in Settings' list only, and lines that said a page had moved are gone.
- PC: a music key shows what it does: play, next, or louder.
- PC: the charts on Stats say what their top and bottom stand for, and figures an app never shares are gone.
- PC: Tap, Hold, Tap twice and Shift are one row in a key's panel. Its ⋯ has Duplicate, Make it a folder, Pin and moving it.
- PC on a wide screen: Home's deck has the same keys as the Deck page, volume bars included, and Hide sits in each column's title.
- PC: Daylight and Studio have a soft edge round the page instead of a dark one.
- Phone: While live is the second tab in Settings, right after Look.
- Phone: times follow your phone's own clock, and a reminder's time can be typed as 3:30 PM or 15:30.
- Website: with no connection it says so, and a page that isn't saved opens by itself once you're back online.
- PC: every side panel (Help, Panic, Add a phone, + Add and Comes up by itself) opens beside the page, which makes room for it.
- PC: a box left empty says what to type, under the box and above the keys. A Wait step asks how many seconds to wait.
- PC: with no home network, or a Wi-Fi Windows calls public, Add a phone says so above the QR code, with what to do.
- PC: Help for the Deck page and Edit deck says that a click runs a key, and that each change saves itself.
- Phone: the QR scanner has the app's own frame and words, whichever way you hold the phone.
- Phone: the sample deck is a real one, three keys across with Panic, and nothing jumps when you tap.
- Phone: when setting up, you see how long the screen stays on, and pairing says it's step 3 of 3.
- Phone: with Android's largest text, key names show whole and every key in a row keeps one height.
- Phone: while it looks for your PC, a line moves and Cancel takes you back.
- Phone: the hand and key size you pick when setting up are filled in and ticked.
- Phone: in list view the icon stands beside the name, and the red or green line no longer runs through the words.
- Website and docs: the pictures of both apps show them as they look today.
- Website: the docs have their search and every page's name at the top, not at the side, and the light and dark button is in the bar at the top.
- Website: Try it here looks like the app today, with white for the scene on air and a red or green line on a key.

### Fixed

- PC: Panic pressed while OBS was fading between scenes could leave viewers on that scene, whatever you pressed next. Scene keys keep working after it now.
- PC: with OBS's Studio Mode on, Panic pressed in the middle of a fade didn't hide the scene. Now it does.
- PC: the first start picks the deck made for what you chose. Everyday used to start with the Work deck.
- PC: Home no longer waits for OBS when you don't use OBS.
- PC: the lines on Stats run from one edge of their chart to the other in a window of any size.
- Phone on its side: Try again and Pair again show beside the words while it reconnects, instead of below the bottom edge.
- Phone on its side: the first screens, pairing, Clock, Helper and Talk timer had buttons cut off the same way, Helper's Panic among them.
- Phone on its side: when the PC can't be reached, your deck shows beside the message. Preview keeps On air beside the pictures.
- Phone: every talk length shows on the Talk timer, and Pair again shows on a small phone held upright.
- Phone: the QR scanner turns with the phone, and on Light the clock and battery stay dark after you turn it.
- Website: a page left open or opened offline could keep an old version's download links. It now moves to the newest version as soon as there's a connection.
- Website: the light version has its design back, and Full site on it works.
- Website: a slow connection gets the light version by itself, as meant.
- PC: Sunday is no longer cut off in a deck's Working hours.
- PC: icons in warnings sit beside their words, not in the corner.
- PC: with Light effects on, pop-ups no longer have a grey block under them.
- PC: the version on About and the words under Stream health are no longer cut.

## 1.0.0-beta.9 · 22 December 2026

### New

- Bar keys: pick their steps, finger travel, a saved level that ticks harder, sending only on let go, 2 or 3 keys tall, and what a tap does.
- On the watch, tap a bar key and turn the crown to step it.
- Right-click a key to type over its name where it is. More options opens the full panel.
- The tablet and the PC's deck can keep an order of their own.
- Suggestions in Settings: up to three, each with why, Not now and Never, and Undo for what they did.
- Focus on the phone pauses during a call on the PC and carries on after. Reminders by the clock show on the phone.
- Keys for Vegas Pro and Filmora.
- On a screen 2200 pixels wide or more, Home shows three columns: your figures, the deck and chat. Each can be hidden.
- Arrange Home: drag a widget by Drag onto another to put it there, or drag one from Add a widget into the place you want.
- Home's Lights widget: your Philips Hue rooms and Elgato light, on or off as each says, with Turn on, Dimmer and Brighter. Evening's Home has it.
- Your calendar: paste its private iCal link in Settings › Other apps. Home's Tomorrow lists tomorrow's events, and a tablet shows your next call.
- Edit for draws the device you picked, with its keys in order and Panic where it sits. The watch and the mini deck can keep an order of their own.
- The mini deck's last key is Panic, so it shows five of your keys.
- A timer key on the PC's deck lists 5 to 120 minutes first, then Start, as on the phone.
- Light bar keys: drag your Elgato light's or a Hue room's brightness and warmth. The warmth bar shows the light's own colour.
- Three more phone widgets: Mic, Four keys and Stream health. The Live widget shows how long you've been live.
- Show on › Widgets picks which keys the Four keys widget shows.
- First run has six steps: a welcome, what you'll use it for, the apps found on this PC, your phone, your look, then your decks.
- Ready decks as designed: Streaming gets Scenes, Controls and a Mix page of bars; Meetings a Desk page; Work, Editing, Gaming and Everyday come in pages.
- Everyday's Good night key turns off a Hue light, hides the windows and locks the PC. A light key with no light set up says Set up a light.
- A key for Teams, Zoom, Discord or an editing app says Open Teams, and is dimmed, while that app is closed.
- Transition length bar key: drag how long OBS's scene transition lasts, from 50 ms to about 2 seconds.
- Website: Try it here has a Music bar to drag, the four looks and, on a computer, a code to open the demo on your phone.
- Website: a page for addresses it doesn't have, the light version by itself on a slow connection, and Send the Windows link to my PC on a phone.
- Docs search: when nothing matches, the closest pages are offered.
- Settings › Modules says how many keys each module's switch hides. About says when it last checked for updates, or that there's no internet.
- A greyed item in a key's or tab's menu says why while the pointer is on it.
- Phone: if Panic can't reach the PC, its sheet says so in red with Try again. A lost PC keeps your deck in view, dimmed, with a banner.
- Phone: Mark and Next song Quick Settings tiles.
- Phone: during a Teams or Zoom call, the deck's status line shows the call's time.
- Phone: bar keys for a sound have a speaker button to mute, and step marks up the side.
- Browser deck on an iPhone: Settings for look, key size, flash, motion, keeping the screen on, and Forget this PC.
- Phone: the first tour card rings a key to try and moves on once you tap one. The tablet's Snippets says how to make one when there are none.
- Phone Chat says No new messages for 5 minutes when the chat has gone quiet.
- A call that starts while you're live keeps Streaming on and offers Meetings, on the phone and the PC.
- Home's This call widget: Mic and camera, Raise hand, Leave and today's calls. Meetings' Home starts with it.
- Phone's Sounds page has a bar for all sounds at once. A sound file that can't play is named.
- Settings › OBS Studio says what the connection found: scenes, your mic and the replay buffer. A password OBS refuses is said beside its box.
- Settings › Before you go live has a Windows pop-ups line with Open Windows settings, for Do not disturb.
- Settings › Other apps › Check lists Teams, Zoom, Discord and Slack, open or not.
- Gaming deck: a Game volume bar for the program in front, so it follows whatever game you play.
- Mute all sounds key: OBS's mic and desktop sounds at once, each keeping its level. A bar for a sound OBS hasn't got shows a dash.
- A running timer key empties like a bar as the time goes, and turns red once it's over.
- Mark in my notes key: the time on a new line in Home's Notes. The Meetings deck's Desk page has it.
- Work deck: a Snippets page. A snippet can be Private, so phones show only Private snippet. Typing keys say Unlock your PC first at the lock screen.
- A key for a program or file that's gone says Not found, and Edit deck says to replace it with Browse.
- Festive touches are Off, Calm or Full, with a preview of the lights. Calm leaves out the snow.
- Up and down bar key: for what no app reports, like timeline zoom. It shows a dash and presses a shortcut each step. Editing has Zoom and Speed.

## 1.0.0-beta.8 · 21 December 2026

### New

- Modes change your phones' deck, quiet pop-ups and the accent when you go live, open a program or reach a time.
- Settings › Modes has Streaming, Meetings, Work and Evening to start with. Switch by themselves stays off until you turn it on.
- Switch mode by hand from the status at the top. A hand switch holds until the next thing that starts a mode.
- When a mode comes on by itself, your phone says which and why, with Stay on to keep the one before.
- Arrange Home: each mode has its own Home. Move, size, add and remove widgets, and Reset puts back one mode's Home.
- Home's new widgets: Quick keys, Chat, Next show part, Now playing, Stats chart, Notes and This week.
- Look and feel: pick square, rounded or round keys, and compact, normal or roomy spacing. Phones that follow the PC take both.
- Look and feel's From my channel art takes your accent from your picture in Profile, and a preview shows your keys.
- The phone's Feel and sound: a Try me key, how strong the tick is, key sounds, keys that move, and how long to hold.
- The phone asks once to use Saver if the deck draws slowly, and shows a newer version your PC found, with Later.
- Volume slider keys are bars: drag them on the phone, or drag or use the wheel on the PC's deck. Slide sideways on the phone for steps of 1.
- A countdown key on the phone lists 5 to 120 minutes, then Start.
- Sounds › Settings › Where sounds play: Stream, Into my mic so your calls hear them too, or Only here.
- Settings › Tips and reminders: everything that repeats, how often it shows, a switch each, and Quiet mode to hold them all.
- Not now three times stops the favourites suggestion, with Turn back on. Later on a newer version waits for the next one.
- On a tablet, Work shows the call open on the PC with its time, a big Mic and camera button, and call notes with Mark and Copy.
- Settings › Backups › A picture of your deck saves the deck's first page as a PNG for posting, with a small mark of the app.
- A deck file that needs a module that's off asks to turn it on. A file from a newer version says which version it came from.
- Battery and speed › Saver on battery: an unplugged PC uses Saver until it's plugged in again. Phones do the same under 20% battery.
- GIF keys hold their first frame on Saver and with Reduce motion, on the PC and the phone.
- A phone's new job, Talk timer: time left on a ring, slides a minute, Previous, Next and Black screen, and a buzz at 5 minutes left and at the end.
- The phone's first run asks which hand holds it, the key size, buzz and keeping the screen on, before pairing. Skip leaves right hand and medium keys.
- The website's Start with a deck made for you: pick what you'll use it for and see your starting decks, with the right download for your computer.
- On an iPhone or iPad, the browser deck shows how to keep it on the home screen, once. Keys flash when pressed, as Safari can't buzz.
- Edit deck's Edit for: pick Phone, Tablet, Mini deck, Watch or PC deck, and the keys that don't show there are dimmed, with a count.
- Edit for › Watch has Copy the phone's first keys, which Undo puts back.
- Into my mic looks for a virtual cable, offers the free one if there's none, and shows the three steps once it's found.
- Settings is one list in five groups: You, What it controls, Devices, Trust and App, each item on a page of its own.
- Stats: frames per second, bitrate, dropped frames, frames missed by OBS and by the encoder, a 30-minute bitrate chart, one tip and Copy a report.
- Edit deck saves itself: each change goes to your phones a moment after you make it, with no Save button. Done closes it, and Undo puts back a change.
- While you're live, changes to the deck on your phones wait until the stream ends, so keys never move under your finger. Apply now sends them at once.
- In Edit deck, right-click a key (or Shift+F10) for Edit, Rename (F2), Change icon, Duplicate, Move to and Remove.
- The usual shortcuts: Ctrl+comma opens Settings, Ctrl+1 to Ctrl+9 open pages, Ctrl+B folds the side menu.
- Removing or moving a key or page shows an Undo bar for 10 seconds.
- A key's menu has Show on, to keep a key off the phone, a tablet, the mini deck, the watch or the PC's deck.
- In Edit deck, Ctrl and an arrow moves the picked key, Ctrl+M moves it to another page, and Esc puts back a key you're dragging.
- A key's menu has On the watch: pick up to six keys for your watch, from any page. With none picked, it shows the first page's keys.
- Stats has Editing, Meetings and This PC tabs: the processor, graphics card, memory and free space, and Windows' mic in Meetings.
- Stats opens on what you're doing now: Streaming while live, Editing with an editor open, Meetings with a call app open.
- Stats on the phone: frames per second, bitrate, dropped and missed frames, and a bitrate chart, every 2 seconds.
- The phone has the four looks too: Same as the PC, or its own Midnight, Daylight, Studio or Mono.

### Improved

- The phone's clock, helper, tally light and Identify screens follow the new design, with Panic 64 tall.
- Holding a key on the phone says what it does and that keys change on the PC, in Edit deck.
- A calmer look on the PC, the phone and the website: black pages, grey cards and keys, one orange for the main action, and no glow.
- Four looks: Midnight (the start), Daylight for bright rooms, Studio in warm grey, and Mono in black and white with outlined keys.
- A look you picked before opens as Midnight.
- Panic's red is a little deeper, so its white words read clearly.
- Keys are flat with their icon and name centred. The scene on air turns white, and a line along the foot lights red on air or green when on.
- A key travels down a little as you press it, on the PC and the phone.
- Go live on the phone is the orange main button. Buttons that delete for good are red and come after the safe choice.
- The message after a change is a light bar at the bottom of the PC window.
- Home while live shows the time on air large, Panic beside it with its shortcut, and four figures that each say what they mean.
- The bar at the top shows how long you've been on air.
- Settings › Effects is now Battery and speed on the PC and the phone: Best look, Balanced or Saver. Taps, Panic and the mic are never slowed.
- The app and the website say PC, not laptop.
- The website's buttons are a flat orange, with no violet. Its home shows a deck for every part of your day, bar keys, keys you can feel and the four looks.
- The website's What's new and legal pages follow the new look, and a light version of the website loads fast on slow phones.

## 1.0.0-beta.7 · 19 December 2026

### New

- Giveaways spin a wheel. The first name it lands on wins, or pick Last one left: each spin knocks a name out until one is left.
- Spin to the end keeps spinning in Last one left until someone wins, with Stop.
- The wheel has its own see-through page for OBS: copy its address into a Browser source. It shows only while a giveaway is on.
- The wheel ticks as it turns and throws confetti for the winner.
- Pick how long the wheel spins (3, 6 or 10 seconds), and turn its tick sound on or off.

### Improved

- A new logo: a deck key with an orange status light and the KZ in its corner, on the apps, the website and every icon, including the website's install icon.
- The logo has a bolder small version, so the key still shows in the taskbar, the tray and a browser tab.
- Rest the mouse on a scene in Home's Last stream bar to see its name, length and start. Moving to its name with the keyboard shows the same.
- Click a scene's name under the bar to leave it out of the chapters, and click again to put it back. The chapter before it runs on.
- The Chapters page shows each stream's bar above its chapters, so you can leave scenes out there too.

### Fixed

- In Edit deck, opening a key no longer slides the page right, under the key panel. The keys, Find a key and Undo stay in place, beside the panel.

## 1.0.0-beta.6 · 18 December 2026

### New

- Streaming › Giveaway: viewers type a keyword in chat to enter, and the app draws a winner at random, never twice and never a bot.
- A giveaway can have a time limit and its own sites. Names stay on your PC, and you can remove one or keep someone off the list.
- Your phone's Chat tab shows the giveaway's count and winner, and a held Draw picks a winner.
- The docs have a page on giveaways, and Streaming's pages have their own heading in the docs.

### Improved

- Streaming is a group in the sidebar with Chapters under it. Click Streaming to open or fold it; the app remembers which.
- A red dot shows on Streaming while you're live, and with the sidebar folded it opens a small menu of its pages.
- Show plan and Chat have their own pages under Streaming. Chat on your screen sits on the Chat page too. Settings keeps a line with Open where each one was.
- The Chat page says what chat needs next, such as opening the app on your phone, with Add a phone when none is paired.
- Settings › Modules has a switch for each Streaming page, with Open beside it. Chat on your screen sits inside Chat.
- A page switched off says so where a link to it lands, with Turn on. Its keys say it's off, and nothing is deleted.
- Show plan off stops the part timer, Chat on your screen off closes it, and Chapters off keeps no record of new streams.
- The phone follows the page switches: Show plan off hides its Plan tool, Chat off its Chat tab, and keys say "Show plan is off".
- A vertical stream gets its own chapters and its own bar on Home's Last stream card, alone or beside your normal stream. Its clips count too.
- With only the vertical stream live, the phone shows its time on air, and says the plugin doesn't share speed or dropped frames.
- The chapters page shows one list per stream. Copy every scene change shows only when quick scene changes were left out.
- Your streams lists each stream with its day, time, length and whether it was horizontal, vertical or both.

### Fixed

- Ctrl+K offers Go to Streaming, like the other pages.
- A mark from a key now says it went to Chapters, the page's new name.
- Past streams are no longer deleted after a week: the newest 100 are kept, however old.
- A stream's chapters and marks are no longer lost when OBS reconnects mid-stream, or when the PC app is closed and opened again while live.
- In Edit deck with the actions open, the page name, Find a key, Undo, Close and Save deck all stay in sight beside the panel.
- On the website, the phone menu's arrow no longer sits on the word Menu, and the Android download's words line up like Windows'.

## 1.0.0-beta.5 · 17 December 2026

### New

- Chat on your screen: your stream's chat as a see-through window over your game, for one screen. Clicks go through, and it never shows on stream.
- Show chat on your screen from Settings › On top of your games, a key, the phone or Ctrl+Alt+C. The phone reads the chat, so keep its app open.
- Add a deck from an Elgato profile file in Settings › Add decks from a file. Keys with no match here are named before anything is added.
- A 5-second mic test in the phone's check before going live, judged from OBS's own level.
- Pressing both volume buttons on the phone can run Panic. Turn it on in the phone's Look.
- On the phone, Find a key looks through every page and folder of your deck, and runs the key you pick.
- Keys inside folders can go on the phone's bar too.
- On the phone, a Live strip names anything still hidden after Panic.

### Improved

- Solid red now means only live, on air, muted and Panic. Problems to fix show in amber, and Delete is a plain button with red words.
- The PC's page tabs show one menu at a time: right-click a tab, or a sound, for its options.
- In Edit deck, the key panel sits beside the keys and no longer covers the toolbar.
- In the key panel, what the key does comes right after its name, and a key's steps look and work like a routine's.
- In Edit deck, drop a key on a page tab to move it to that page.

## 1.0.0-beta.4 · 17 December 2026

### New

- In Edit deck, a line names the keys that switch to a scene OBS doesn't have any more.
- Routines have Find a step, so you don't scroll a list of about 190 steps.
- In Edit deck, Duplicate (Ctrl+D) copies a key next to itself, and the Delete key removes the key you're editing. Ctrl+Z puts it back.
- Picked keys can move into a folder on the page, or out of the folder you're in, from the Move to list.
- Pick which page the mini deck shows in Settings › On top of your games.
- On the PC's Sounds page, Listen plays a sound only to you, so you can check it without viewers hearing it.
- While you're live, the phone and the PC warn you when OBS drops frames, sends far slower than usual or loses the stream server.
- On a tablet held sideways, a Live panel beside the keys shows the stream's time, sending speed, dropped frames and any warning.
- A Wear OS watch app: Panic (press and hold), the mic and the first six keys of your deck on your wrist, through your phone.

### Improved

- The PC's first run can show a code for an iPhone or tablet, which opens the deck in its browser.
- The picked choice in the PC's switch-style controls is outlined in the accent colour, so it's easy to see.
- On the phone's check before going live, Go live anyway stays quiet while there's something to fix.
- On the phone, Hold to end the stream is outlined in red, so it doesn't look like Done.
- Wait steps say their unit, like "Wait: 30 s", and Mic Guard's "I meant it" now says Keep it muted.
- In Edit deck, Cancel is now Discard changes while there's something unsaved.
- A key's steps and the deck's page tabs can be dragged to a new place, as routine steps already could.
- A sound's menu on the PC can move it earlier or later.
- The website's first screen is new: the title and downloads on top, then the laptop and phone joined by an encrypted link, with deck keys popping out.
- The website has a menu on phones, says the Android app pairs by scanning the laptop's code, and offers both downloads at the end of the page.
- Narrator names every box and drop-down in the PC app, so you hear "Mic to watch" or "Corner" instead of just "combo box".
- The phone app's download stays small: it leaves out other languages' words and pictures that its libraries bring.

### Fixed

- In the PC's first run, Find it for me says why OBS didn't connect, and OBS's password can be typed in right there.
- On the phone, the page tab no longer stays lit while Plan or Focus is open.
- Making a key a folder no longer throws away what the key did: it becomes the first key inside the folder.
- Deleting a routine asks first, because it can't be undone.
- Pressing Panic a second time no longer breaks Undo: Undo now puts back how things were before the first Panic, not the BRB scene and muted mic.
- On the phone, Pair again asks before it forgets your PC.
- On the phone's Panic sheet, Done is the main button, and Undo all asks before it puts everything back on stream.
- On the phone, a pinned key in the dock now works like it does on the deck: push to talk stays on while you hold it, and long-press and two-tap jobs run.
- Going live on the phone says so when OBS hasn't confirmed you're on air after 20 seconds, instead of waiting forever.
- The phone's show plan says which scene Next will put on air.
- The PC's mini deck no longer shows keys that must be held, like End stream, or push to talk, so one click can't end a stream or leave the mic on.
- Try this key works before you save, for most keys.
- In Edit deck, inside a folder, the toolbar offers New page instead of New deck.
- The key panel's button now says Save deck, because it saves the whole deck.
- When an action is hidden because its module is off, the key panel says which module, and where to turn it on.
- A routine set to run when you go live now runs as you go live, and the "wait while I'm live" choice is no longer offered for stream routines.
- The PC's first run no longer suggests turning on Mic Guard when it's already on, or adding a sound when Sounds is off.
- In Edit deck, a key on the phone's bar now opens in the key panel like any other key, so you can rename it, give it an icon or colour, or change what it does.
- Dragging a key to the phone's bar works even when the bar is below the window: a drop box shows while you drag.
- Keys on the phone's bar can be dragged along the bar to swap them, or up to the deck to take them off it.
- With TalkBack on the phone, hold keys, keys with a long-press or two-tap job and the volume dials can now be used: TalkBack lists what each one does.

## 1.0.0-beta.2 · 15 December 2026

### New

- From 1 December to 6 January the apps and the website wear Christmas lights, a little snow and a Santa hat. Turn it off in Settings › Look › Festive touches.
- Five festive key icons: a Christmas tree, an ornament, a candy cane, a snowflake and a Santa hat.

## 1.0.0-beta.1 · 15 December 2026

### New

- Use a tablet, an iPhone or a second computer as your deck: it opens in the device's web browser, with no app to install.
- Keys can show a moving GIF, on the PC and on the phone.
- Control Philips Hue lights from a key: switch a room on or off, make it brighter or dimmer, or pick a scene.
- Count things on a key, like rounds or wins, and let a key's steps go on only when a count is reached.
- Volume sliders on keys, for Windows or for one app like Spotify or a game.
- One key can take turns between up to five actions, the next one on each tap.
- A shortcut on the PC, like Ctrl+Alt+1, can run any key.
- Beta versions: turn them on in Settings to hear about test versions before everyone else.
- If the app stops because something went wrong, the next start offers a report you can copy and send us. Nothing is sent by itself.

### Improved

- The first time a new version starts, it keeps a copy of your decks and settings as they were. You'll find it under Backups in Settings.
- With Check for updates on, Home shows when a new version is out, with What's new and Download. Before, the check never got an answer.
- Installing a new version closes the running app and opens it again, and uninstalling leaves nothing behind.
- Addresses for Home Assistant, vMix, Streamlabs and Elgato lights work however you type them.
- Start slideshow works in Google Slides too.

### Fixed

- Opening the app a second time brings the open one to the front instead of starting another copy.
- The first start fits small laptop screens.
- A starting deck no longer has keys that say Module off.
- A sound whose file was deleted, or not copied to a new PC, now says so instead of claiming to play.
- If the sound board's list gets damaged, it is kept aside and a fresh board starts, so nothing is written over it.

## 0.76.0 · 14 December 2026

### Improved

- Each sound has Play, its volume and More on its own row.
- On a laptop, keys stay beside the key panel instead of under it.
- The Streaming page shows the stream in progress and whole clip names.
- The panel inside OBS shows with a coloured dot whether OBS and your mic are working.
- The phone has clearer icons, tips when it isn't connected, and smoother chat.

## 0.75.0 · 13 December 2026

### New

- A test report you can turn on in Settings › Privacy and data, to time your taps and Panic.

### Improved

- The phone keeps its pairing in Android's own safe place for keys, and stays paired when you update.

### Fixed

- The Deck page fits every laptop width.
- Mic Guard's warning no longer pushes the phone's keys down, and keys under it can't be tapped by mistake.
- Home's battery warning, mic card and status rings now match what the phone and OBS say.

## 0.74.1 · 13 December 2026

### Fixed

- Kick chat works again.
- YouTube chat takes channel links like youtube.com/channel/… and channel ids.
- On the Deck page a click runs the key; its editor opens only in Edit deck.
- A dragged key no longer sticks half-way.
- A sound's new name no longer jumps back while you type.
- On a wide screen, keys are no longer hidden under the phone's bar.

## 0.74.0 · 13 December 2026

### New

- Connect the phone with a USB cable when there is no Wi-Fi.
- The phone's bar can hold any kind of key.
- An empty page offers ready Streaming, Work or Music keys.
- About shows the version to copy and the licences, on the phone too.
- The phone shows What's new once after an update.

### Improved

- Home shows each stream on its own line when both are live.
- Tap a playing sound's key again to stop it.
- Long names shrink to fit on the PC's keys.

## 0.73.0 · 12 December 2026

### New

- Light, Dark or System look on the PC, the phone and the website.
- Undo in Edit deck, with Ctrl+Z.
- Lock your deck files and logs with a password.
- Two automatic backups of your decks, kept until you delete them.
- Three ready-made routines to start from.

### Improved

- One clear font everywhere.
- The window opens where you left it.
- The phone buzzes once when a tap works and twice when it fails, and says Reconnecting… when the Wi-Fi drops.

## 0.72.0 · 12 December 2026

### New

- Select several keys and move, colour, copy or remove them together.
- Copy and paste keys with Ctrl+C and Ctrl+V, and add all of OBS's scenes at once.
- Press ? or F1 on any page for help with that page.
- Each page can have its own phone bar.

### Improved

- Save and Cancel stay in view in the key panel, and Ctrl+S saves.
- Panic's steps read in the order they run, with your own scenes and sources to pick from.
- vMix and Streamlabs count as live, and Panic cuts them to a safe scene even with OBS closed.
- The app asks before removing a page or a sound.

## 0.71.0 · 12 December 2026

### New

- A volume slider key for any sound in OBS: tap it on the phone for a dial.
- Your own words on a key, like "Guest: Riya" or "Round 3".
- A web request key for smart lights or a home server on your own network.

## 0.70.0 · 12 December 2026

### New

- A Now playing key shows the song and artist, and plays or pauses.
- Nine more ready decks, among them OBS Studio Mode, Zoom, Google Meet, Slack and Key Light.

### Improved

- The PC app uses less power: it redraws only what changed.
- When a phone can't find the PC, the pairing panel says whether Windows is hiding it and lists the usual causes.
- Names on the phone's keys never shrink too small to read.

## 0.69.0 · 11 December 2026

### New

- Pick what you use (Streaming, Sounds, Gaming, Work, Editing, Everyday); the rest is hidden, never deleted.
- After each stream, the Streaming page lists its scene changes and marks as chapters ready to paste.
- Your profile and picture at the bottom of the sidebar.

### Improved

- Adding a key is quicker: one search across every group, and each action shows its icon.
- New deck shows every ready deck as a card with its first keys.

## 0.68.0 · 11 December 2026

### Improved

- A calmer Deck page and a simpler Sounds page.
- Settings in seven short pages, as in Windows.
- Panic can do more, a safe scene for the vertical stream included.
- A fresh look, with a soft glow in your colour and a new logo.

### Fixed

- The last sound no longer plays by itself when OBS opens.

## 0.67.0 · 10 December 2026

### New

- AMOLED Black, the new default look, and three key styles: Soft, Solid and Outline.
- No OBS needed: the first start asks what the deck is for.
- Ready decks for Premiere Pro, DaVinci Resolve, CapCut, Photoshop, Teams, Discord and more.
- Keys for VoiceMeeter, Elgato lights, Home Assistant, vMix and Streamlabs Desktop.
- Counter, stopwatch, countdown and app volume keys, and steps that hold keys down or repeat.
- Drag and drop keys, sounds and routine steps.

### Improved

- The phone works on its side, with square keys and a dock for the mic and Panic.
- 150 icons to pick from, and app keys show the app's own logo.

## 0.66.1 · 10 December 2026

Nothing you'd notice: the apps work as before.

## 0.66.0 · 5 December 2026

### New

- Two new looks: Daylight for bright rooms, and Neon Coast.

### Improved

- In Edit deck, a key's editor opens as a panel from the right.

## 0.65.0 · 5 December 2026

### New

- Sounds and Chat are tabs beside your pages, which you can move or hide on phones.
- Find anything on the PC with Ctrl+K.

## 0.64.0 · 5 December 2026

### New

- The Deck page can put the keys you press most at the front, only when you say so.

### Fixed

- Three colours that were too faint are now easy to read.

## Earlier

Versions before 0.64.0 were early test builds.
