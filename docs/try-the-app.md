# Trying the app

What to try on your laptop and phone, and what to tell me. About 30 minutes.

## Get it

1. On the download website, press **Download for Windows**, or download the `-setup-<version>.exe` file from the GitHub release "Latest test build".
2. Run it. Windows may warn that the app isn't known yet (no paid signature in the free beta): **More info, Run anyway**.
3. If Windows Firewall asks, press **Allow**: that is how your phone reaches the laptop.

## The PC app

1. **First start:** pick what the deck is for (Streaming brings in OBS), then a starting deck.
2. **Home** says OBS is connected (open OBS if not).
3. **Deck:** click a scene key: OBS switches, and the key says **On air** or **Showing**.
4. **Panic:** press **Ctrl+Alt+P** while another app is in front. OBS cuts to your safe scene and mutes the mic. Then **Undo** on Home.
5. **Laptop keys:** try a music key (play/pause), a shortcut key, an app key.
6. **Tray:** close the window. The icon stays by the clock; right-click it: **Open**, **Panic**, **Quit**.
7. **Panel inside OBS:** Settings › OBS › **Copy** the panel's address. In OBS: **Docks › Custom Browser Docks**, paste it. The dock shows Panic and the mic.
8. **Mic Guard with OBS open:** Settings › Mic Guard, turn it on. Mute the mic in OBS and talk: the phone turns red and buzzes.
9. **Mic Guard with OBS closed:** close OBS. Mute the mic in Windows (sound settings, or a key that mutes the mic everywhere) and talk while another app (a call, Sound Recorder) has the mic open. The phone should warn. Unmute: the warning goes.
10. **Ctrl+K:** with the window in front, press Ctrl+K and type part of a scene's name. Enter puts it on air.
11. **Countdown:** Settings › Before you go live › Count down first: 3 seconds. Ctrl+K › **Go live**: it counts 3, 2, 1 (try **Cancel** once), then the stream starts. Stop the stream in OBS afterwards.
12. **Effects:** Settings › Effects. Note what Auto picked on your laptop (the line under it says), then try Light.
13. **Undo from anywhere:** in another app, press Ctrl+Alt+P, then Ctrl+Alt+U. Everything Panic hid should come back. If Settings says a shortcut is used by another app, tell me which.
14. **Icons and the bar:** Deck › Edit deck, pick a key, **Choose an icon**, pick one, then **Pin to the phone's bar** and **Save deck**. The phone's bar should show it with that icon.

## The phone app

1. Download the `-android-<version>.apk` on your phone and install it. It installs over the earlier Android app.
2. On the PC: **Phones › Add a phone**. On the phone: **Scan the QR code**, allow the camera. Or pick your PC from the list and check the six digits.
3. The phone shows your deck. Tap keys, **Panic** and **Undo**.
4. Close the phone app and open it again: it reaches the PC by itself.
5. **Sounds:** play one from the phone.
6. **Chat:** on the PC, Settings › Chat on your phone: type your Twitch name, YouTube @handle and Kick name, then **Save chats**. On the phone, **Chat** shows them while you're live; each line names its site.
7. **Look › Language:** switch to Hindi and back.
8. **Preview:** open Preview for 2 minutes. On the PC, watch the app in Task Manager: note its CPU.
9. **Number keys** (while live, or recording a test stream): add Time live, Dropped frames and Sending speed keys on the PC. The phone shows the numbers; note if they match OBS's bottom bar.
10. **Levels dials:** drag a dial. Each step should give a small tick; try Fine and Fast.
11. **On its side:** turn the phone. Keys should sit beside the bar, nothing cut off.
12. **Effects:** Look › Effects on Auto. Note whether a key dips when pressed on the Asus.
13. **Show plan:** make a plan with a 2 minute part, start it. At 1 minute left the phone should buzz.

14. **Test mode:** Sounds › Test mode, play a sound. You should hear it in your headphones; a test recording in OBS shouldn't have it.
15. **Preview:** turn on Preview first, tap a scene, then **Next** and a transition, then **On air**.
16. **Skip for now:** on a phone that isn't paired yet, tap Skip for now: an example deck shows, and its keys say they're examples.
17. **Long press and two taps:** on the PC, Edit deck, pick a scene key, **When it's › Long pressed**, **Pick** BRB, **Save deck**. On the phone, a long press on that key should put BRB on air, and a tap its own scene. Note whether the tap still feels instant.
18. **Tray alerts:** close the PC window and pick Keep running (it stays by the clock). Mute the mic in OBS and talk: a silent pop-up by the clock should say so. Note how fast it shows.
19. **Templates:** Edit deck › **New deck** › Streaming › **Use**. Its scene keys should be your OBS scenes. Cancel to throw it away.
20. **Browse…:** Edit deck, add a key, **Open an app**, **Browse…**, pick a program. The key should take the program's name; **Try this key** should open it.
21. **Live now:** start a test stream; the Deck page should show time on air, dropped frames, sending speed and Mic Guard, matching Home.
22. **Icon groups:** Edit deck, pick a key, **Choose an icon**: the groups Stream, Sound, Apps, Layout and Work show above the icons.
23. **Shift:** Edit deck, pick a scene key, **When it's › On Shift**, **Pick** BRB, **Save deck**. On the phone, tap **Shift**, then that key: BRB goes on air and Shift turns off.
24. **Phone jobs:** on the PC, **Phones › Opens on › Tally light**, pick a scene. The phone should show the tally light at once. Turn the phone's screen off, pick **Deck** on the PC, wake the phone: it should go back to its keys.
25. **Look:** Settings › Look. Try AMOLED Black, Light and Dark, and a few accents. Every word should stay easy to read. AMOLED Black and Orange put it back.
26. **After the stream:** add a **Mark this moment** key (Edit deck). Go live, tap it twice a minute apart, save a clip, then stop the stream. Home › What happened › **After the stream**: rename the marks, press **Copy chapters** and paste into Notepad. It should start with 00:00.
27. **Closing the window:** close the PC window. It should ask **Keep running** or **Quit**. Pick Keep running: the tray icon stays and Ctrl+Alt+P still works. Close again, tick **Remember my choice**, Keep running: the next close shouldn't ask. Settings › Closing the window › Ask me puts the question back.
28. **Routines:** Routines › **New routine**. When: **I go live**. Then: add **Switch scene** (pick one), **Wait** 5 seconds, **Switch scene** (another). Save. Start a test stream: the scenes should change by themselves, and Recent runs should say Done. Press **Try it now** and then Panic at once: Recent runs should say it was stopped by Panic. Then Edit deck, add **Run a routine**, pick that routine, and press the key on the phone: the scenes should change the same way.
29. **More numbers:** Edit deck, add **Number: OBS's processor use** and **Number: clips saved**. Go live: the first should match OBS's own Stats window (View › Stats, CPU), the second should go up by one each time you save a clip.
30. **Clip saved:** turn on OBS's replay buffer, go live, close the PC window (Keep running), and save a clip from the phone. A silent pop-up by the clock should say **Clip saved** with the file's name; click it: File Explorer opens with the clip picked.
31. **Mic light:** Settings › Mic light › **Always**. A small light should appear top right: mute the mic in OBS, it should say **Muted** in red; unmute, **Mic on**. Open a game (borderless or windowed) and click where the light is: the click should reach the game, and the game should keep the focus. Tell me if the light ever took the focus, or showed up in the taskbar or Alt+Tab.
32. **Mini deck:** press **Ctrl+Alt+K** with a game in front (borderless or windowed). Six of your keys should appear on top, bottom right. Click one: it should run, and the game should keep the focus (keep typing or moving in it). Drag the deck's top somewhere else, press Ctrl+Alt+K twice: it should come back where you left it. Tell me if it ever took the focus, or showed in the taskbar or Alt+Tab.
33. **This phone (Look):** on the phone, Look. Turn on **Buzz when I tap**: each key tap should tick. **Lock to upright**, then turn the phone: the deck should stay upright. **Hide the phone's bars**: the clock and back buttons should go; swipe from the edge to see them. **Dim after a minute without a tap**: wait a minute: the screen should go dark; the first tap should only wake it. Type a new name, **Rename**: the PC's Phones page should show it. Last, **Unpair this phone**, **Unpair**: the phone should show Pair with your PC, and the PC's Phones list should no longer have it. Pair again with the QR code.
34. **Tiles:** pull down from the top twice, tap the pencil, and add the app's five tiles. With the app closed and off air, Panic, Save clip and Mute everywhere should say Not connected. Open the app: they should come alive. **Desk sign**: the app should open on In a meeting; tap the tile again to take it down. **Focus**: the app should open with the ring running.
35. **While live:** go live (a test stream), then close the app. A notification should say **On air** and your mic. Tap **Mute** in it: OBS's mic should mute and the notification say Mic muted. Pull down twice: **Save clip** should save a clip, and Panic should open the app on its question. Lock the phone: the notification should show on the lock screen. Stop the stream: the notification should go by itself within a few seconds. Tell me the Android version, and if Android asked about notifications.
36. **Sounds:** on the PC, Sounds. Add two sounds. **More** on one: Group **Memes** (Enter), turn on **Fade in and out**, set **Plays for** to 3 s with **Shorter**. On the phone's Sounds page, buttons **All** and **Memes** should show above the sounds. Play the trimmed one: it should come up softly and stop after 3 s. Turn on **Play both**, play one sound and tap the other while it plays: both should play. Turn on **Quieter music while a sound plays**, play music on the laptop (captured by OBS's desktop sound) and play a sound: the music should go down in OBS's mixer and come back after. Tap a sound twice fast: it should play once.

37. **First run:** first save your decks (Settings › Decks in files and backups › Save decks to a file › **Every deck**), because Start over empties them and unpairs your phones. Then Settings › **Start over…**. The app should show **Step 1 of 4: Connect OBS Studio**. With OBS open, press **Find it for me**: it should say **Connected to OBS Studio**. **Next: pair a phone**: scan the code with the phone app; the step should tick. **Next: pick a deck**: pick **Streaming**. **Next: try it**: tap the key it names on the phone. It should say **It worked** and how fast the phone answers, and OBS should switch. Tell me the number.
38. **Phones:** on the PC, Phones. Next to your phone: its Android version, Wi-Fi, battery and **Answers in … ms** should show. **Identify**: the phone should show its name big for 3 s and buzz. **Effects › Light**: the phone's Look › Effects should say Light. **Opens on › Clock** (live or not): the phone should show the time live; **Helper**: the mic and Panic. Tap **Deck** on the phone to go back.
39. **Home:** with Mic Guard on, talk: the bar under the mic's name should move. After a short test stream where you switch scenes twice and press a Mark key, Home should show **Last stream** with the scenes as a bar, their times, and a tick for the mark.
40. **Push to talk:** on the PC, add a key: **Push to talk**, your mic. Mute the mic in OBS. On the phone, tap the key once: the mic should stay muted. Hold it and talk: OBS's mic should be on and the key say **Talking…**; let go: muted again. Hold it and turn the phone's Wi-Fi off: the mic should mute within a few seconds.
41. **Work keys:** add a **Type a text snippet** key with `Today is {day}, {date}` and press it in Notepad: it should type today. Add **Snap window left**, **Window to the other screen** (if you have two) and **Next desktop**, and try each with a window in front.
42. **Desk sign:** give your second phone (or this one) the job **Desk sign** on Phones. Add a **Set the desk sign** key with **In a meeting**: pressing it should change the sign. On a phone with keys, open **Focus**, turn on **Desk sign follows focus**, start 25 min: the sign should say **Focus**; **Stop**: **Free**.
43. **Mic Guard in a call:** close OBS, open Teams or Zoom, turn on Mute everywhere and talk. The phone should say **You're talking while muted in your call**, name the app, and show **Your voice right now** moving as you speak. **Unmute in Teams** should unmute Windows' mic.
44. **A silent mic:** live (a test stream), unplug or mute the mic at its device for 2 minutes. The warning should show two checks. **Check again**, then say nothing: after 10 s **Didn't work**. Plug it back, **Try again**, talk: the warning should go. Next time, **I'm quiet on purpose**: it should stay away 5 minutes.
45. **Start with Windows:** Settings › Starting and updates › **Start with Windows** on. Restart the laptop and sign in: the app's icon should be in the tray, no window. Open it from the tray. Turn it off: next restart, it shouldn't start.
46. **Update check:** turn on **Check for updates**. Nothing should show while this is the newest version. Tell me if Windows asked anything.
47. **Recording space:** Home's check (with a Record or Clip key on your deck) should say how many GB are free where OBS records. Tell me if the number matches File Explorer.
48. **Panic, pick what to hide:** Settings › Panic › **Ask first on phones** on. Tap Panic on the phone: pick **Mute mic**: only the mic should mute. **Undo**. Go live (a test stream), tap Panic, then hold **Hold to end the stream** until the bar fills: the stream should stop. A quick tap should do nothing.
49. **New deck:** Edit deck › **New deck**: type a name, tick **Only decks that work without OBS** (Streaming should hide), pick Work: the deck should have your name. **Start empty** should make a deck with one empty page.
50. **What happened:** restart the app: Home's **What happened** should still show the earlier lines. Settings › Privacy › **Until I quit**: after a restart it should start empty.
51. **Look:** Settings › Look › Accent › **Your own**, drag the slider to light blue: the line under it should say the guard darkened it. **Contrast › High**: grey words should get brighter. The phone's buttons should take the same colour within a second.
52. **Effects:** Settings › Effects › **Scene pictures on keys** on. Switch scenes in OBS: each scene key on the PC's Deck page should show a small picture of it. Tell me if OBS's CPU in Task Manager jumps when you switch.
53. **Apps and games:** Edit deck › add **Open an app**. Under **Apps and games on this PC**, pick an app you use (Spotify, Discord): the key should take its name. **Try this key** with the app closed: it should open. Press it again: no second copy, the app should come to the front. Change it to **Bring it to the front**, close the app, press it: the phone should say it isn't open, and nothing should start. Then pick a game, **Open it, then switch scene**, pick your gameplay scene: press it with the game closed: OBS should switch only once the game's window shows. Tell me if a game's key said it can't tell which window is the game's.
54. **Your own pictures:** Edit deck, click a key, **Choose an icon** › **Your own picture…**, pick a PNG or JPEG: the key should show it on the PC and, within a few seconds, on the phone. Move the original file somewhere else: the key should keep it. Add an app key from **Apps and games on this PC**: it should take the program's own icon. Tell me if an icon came out black or blank.
55. **Show plan:** Settings › **Show plan** › **Make a plan**: two parts, 1 minute each, each with a scene. Edit deck › add **Show plan: next part**. Press it: OBS should switch to the first part's scene, and the key (on the PC and the phone) should count down from 1:00, then say **Over by …**. Press again: the next part. Open **Plan** on the phone: it should show the same part and time.
56. **Break with a timer:** add **Break with a timer**, 1 minute. Press it: your BRB scene should go on air and the key should count down. Press it again: the scene you left should come back. Tell me if it found the wrong scene.
57. **Routine steps and Recent runs:** make a routine with 3 steps and a **Run a routine** key for it. Press the key on the phone: it should say **Step 1 of 3**, then 2, then 3. Quit the app and open it again: Routines › **Recent runs** should still list the run.
58. **Mark from chat:** while live, hold a chat line on the phone and tap **Mark**: After the stream should list the mark.
59. **Make it a key and Next time:** stream for a few minutes and put one scene on air twice by hand in OBS. Stop. Home › After the stream: **Make it a key** should offer that scene; press it and the Deck page should have the key. Type a note under **Next time**, press **Keep**: Home › **Go live** should show it in the check.
60. **Snippets in Ctrl+K:** make a Type text key with `{date}`. Press Ctrl+K, type its name: it should say **Copy snippet**. Enter, then paste in Notepad: today's date should be filled in.
61. **Mini deck gaps and See-through:** open a game or a video, then Ctrl+Alt+K. Click between two of the mini deck's keys: the click should reach the game, not the mini deck. Settings › On top of your games › **See-through**: you should see the game through it.
62. **Panel at 220 px:** in OBS, drag the panel's dock as narrow as it goes. Panic, Undo and the scene should stay readable with no sideways scroll. Tell me the narrowest width OBS allows.
63. **Home screen widget (phone):** hold the home screen › Widgets › drag the app's widget in. Connected: it should say On air or Off air and your mic, with **Save clip** and **Mute everywhere**. Quit the PC app: it should say **Not connected** within a few seconds, with only **Open**. Then open the phone app again, go to Android's Settings › Apps › the app › **Force stop**, and look at the widget: tell me what it says. Tap Save clip on it: it should say Not connected.
64. **Phone Effects switches:** Look › This phone › **Hold pop-ups while live** on, go live, press Save clip: no line under the keys until the stream ends. **Scene pictures on Preview** off: the Preview page should show no pictures. **Live levels** off: Mic Guard's warning should show its words without the moving meter.
65. **Small screen:** on your Asus, Look › Key size: Large should show 2 keys across, Medium 3, Small 4, with no word cut mid-letter and the bar always in view. Tell me the phone's screen size if anything looks squeezed.

66. **Favourites:** these need two weeks of use, so nothing shows at first. Settings › Privacy: **Suggest my favourites** should be on, and **Forget the counts** should say how many presses are counted after you tap a few keys on the phone (not **Try this key** in the editor: that never counts). Press **Forget the counts**: it should say **Nothing counted**. In two weeks, if the Deck page asks **Put your favourites first?**, tell me whether the keys it names are the ones you use most.

67. **Tabs and the sheet:** on the PC, Deck › **Edit deck**. Beside **Main** you should see **Sounds** and **Chat**. On Sounds press **⋯**, then **Move left** until it's first, then **Save deck**. On the phone, Sounds should be the first tab. Tap your picture (top left): **Settings** should rise from the bottom.
68. **Sidebar:** on the PC, the sidebar should show the name at the top, **Find anything** (click it: Ctrl+K's list opens), then **Stream** and **Set up**. In Settings › Look, pick a light look: rows under the mouse should go a shade darker, not black.
69. **Looks on the phone:** Settings › Look › **Use on phones too** on. Pick **Dark** and the **Teal** accent: within a few seconds the phone should turn grey with teal buttons. Pick **Light**: the PC goes light, the phone stays dark. Pick **AMOLED Black** and **Orange** to go back.
70. **Key panel:** Deck › **Edit deck**, click a key. A panel should slide in from the right. Say whether it covers any keys at your laptop's size, and whether **Done** and Esc close it.
71. **Slint badge:** on the download website, the small Slint badge should be at the very bottom; clicking it opens the licences page at **Made with Slint**. The PC app's **About** no longer shows it.
72. **The app's own top bar:** the window has no Windows title bar now; the bar at the top holds the sidebar button, **Find anything**, the on-air chip, then minimise, maximise and close. Try each, and tell me which fails:
    1. Drag the bar's empty space: the window moves.
    2. Double-click it: the window maximises; again: it comes back.
    3. Drag the bar to the screen's left or right edge: it snaps to half the screen.
    4. Hold the mouse on the maximise button (Windows 11): Snap layouts should appear.
    5. Resize from each edge and each corner.
    6. Maximise at 125% and 150% display scaling (Windows Settings › Display › Scale): the bar and buttons stay sharp and in place.
    7. With two screens, move it to the other one and maximise there.
    8. Press close: it should ask Keep running or Quit, as before.
    9. Right-click the bar's empty space: Windows' window menu should open.
    If the bar won't move, resize or snap: Settings › The window › **Use Windows' title bar** brings Windows' own bar back.
73. **Your phone on the PC:** Deck page: your keys should show inside a phone, three across. Press **On its side**: three rows. Compare with your real phone held both ways and tell me what differs.
74. **Settings by what you use:** Settings › What you use: switch **Chat** off. Its section and its line in **Jump to** should go; switch it on and they come back. In **Look**, click a look card, an accent dot, and move **Text size** to Larger: does every page's text grow, and does anything get cut off?
75. **The phone's look:** on the phone, tap your picture at the top left › Settings › Look › Text size and drag from A to A: does every word grow? Open Levels: are − and + easy to hit? Unpair and pair again: is the pairing screen clear? Tell me anything that looks unfinished.
76. **Tooltips:** rest the mouse on **Panic** on Home, on the sidebar's fold button, and on the (i) beside Settings › OBS Studio › Use OBS. A short line should appear after a moment and go when you move away. Fold the sidebar and rest on an icon: its name shows. On the phone, press and hold the eye at the top: "Preview" shows for a moment.
77. **The new logo:** after installing, look for the K mark on Setup.exe, the Start menu entry, the taskbar while the app is open, the tray by the clock, and the top bar. On the phone, find the app on the home screen: the same mark, and in themed icons (Android 13 and newer) a one-colour K. Tell me anywhere the old plain icon still shows.
78. **Drag and drop:** Deck › Edit deck: drag the first key onto the fourth. The others should slide to make room, and it lands there. A plain click still opens the key. On Sounds › Pads, drag a pad; on a routine, drag a step down. Does anything feel slow or jumpy on your laptop?
79. **App logos:** make an app key (Edit deck › Add a key › Open an app, pick Spotify, Chrome or any program). On the phone it should show only the program's own logo. Turn on Look › This phone › Show words: the name comes back. If you have app keys from before, restart the PC app: they should get their logos too.
80. **More icons:** Edit deck › pick a key › Choose an icon. The drop-down should list 9 groups (Stream to Symbols). Open Gaming and Media: do the icons read clearly on the key and on the phone?
81. **Ready decks:** Edit deck › New deck: under the starting decks, find Editing apps, Office, Gaming and Everyday. Press Use on the one for an app you have (Premiere Pro, CapCut, PowerPoint…), save, and try a few keys in that app.
82. **Macros:** Edit deck › pick a key › add steps: Only if a program… (notepad.exe, is in front), Hold keys down (shift), Type a text snippet (hello), Let keys go (shift), Repeat the steps above (3). Open Notepad and press the key: HELLO three times? Press it with Notepad behind another window: nothing should happen.
83. **Key types:** add a Counter, a Stopwatch and a Countdown (1 minute) from Timers and counters. Tap each on the phone: does the key count? Long press the Counter: back to 0? Play music in Spotify or Chrome and add App volume down (spotify.exe or chrome.exe): does only that app get quieter, and does the key say its level? Try Choose sound output and Close the window (long press) on Notepad.
84. **vMix or Streamlabs** (if you use one): for vMix, turn on Settings › Web in vMix, then in our Settings › Other apps type 127.0.0.1, and add a vMix function key (Cut). For Streamlabs Desktop, copy its token from Settings › Remote Control › Show details into ours, and add a Streamlabs scene key. Press them: does the app do it, and does the key say so? Tell me any words it shows if not.
85. **VoiceMeeter, Elgato, Home Assistant** (any you have): with VoiceMeeter open, add VoiceMeeter mute on/off (Input 1) and press it: does VoiceMeeter’s mute light up? For an Elgato light, type its address (from Control Center) in Settings › Other apps and try Light on/off. For Home Assistant, add its address and a long-lived token, then a key with light.toggle and one of your lights.
86. **Panels on the Deck page:** open the Deck page. Beside the phone you see Mic (What happened is on Home only). Press **Panels**, tick Sounds and Before you go live, then pick Under the phone: do they move under it? Close and open the app: are they kept? With all four showing while streaming, how much CPU does the PC app use in Task Manager?
87. **The phone's dock:** on the phone, open Look › Tools in the dock and tick Sounds and Levels. Do they show next to the mic and Panic, and does each open its page? Pick Left under Panic, and the dock on its side, then turn the phone: is the dock on the left?
88. **More settings:** open Settings and scroll to the end: is there a **More settings** button after About? Pick Effects in Jump to: does it open the fold and take you there?
89. **Your picture:** on the PC, Settings › Profile, **Choose a picture…** and pick a photo. Does it show round in Settings, and on the phone beside the deck's name? Press **Remove**: does the phone show the first letter of your name instead?
90. **Tab options:** in Edit deck, each tab has **⋯**. On a page pick **Rename**: does its name turn into a box you type in (Enter keeps it)? Try **Move right** and **Remove page**, and on a deck **Rename** and **Remove deck**.
91. **Sounds:** the grid and list buttons switch the view. On a pad, **⋯** › **Rename**: type and press Enter. Drag the **Volume** slider, then **Stop all sounds** while one plays. The sliders button opens **Play both** and **Quieter music**.
92. **No sound by itself:** play a sound into OBS and let it finish. Close OBS and open it again: does it stay quiet? (A sound played with an older version may play once more; after one sound with this version, it stops.)
93. **Phone settings:** tap your picture (or the logo) at the top left of the deck. Does **Settings** open with tabs (Look, Dock, Screen, While live, This phone), each showing only its own settings? Is the old sliders button gone from the top? Pages can no longer be moved or hidden on the phone: they follow the PC's order.
94. **The new top bar and Home:** the logo and name sit at the top of the sidebar; the bar shows the fold button, Find anything, the page name, the OBS chip and the window buttons. Drag the bar: does the window move? The sidebar has no Mic Guard switch. Home has no Panic, Go live or Your decks, and the check box is only as tall as its lines.
95. **Vertical on air:** with a vertical stream, put a vertical scene on (by its key or in OBS). Does its key show the on-air mark on the phone and on the Deck page?
96. **Panic, your way:** Settings › Panic › **Add a step**: pick **Vertical stream scene**, type your vertical safe scene, **Add**. Press Panic: does the vertical stream cut to it too?
97. **The new look:** the window is black with the page on a rounded panel and a soft orange light at its top. The logo is a bold amber-orange pixel KZ on black: on the window, the taskbar, the desktop shortcut and the phone's home screen (reinstall the phone app if the old icon stays).
98. **Look tiles:** Settings › Look has three: **AMOLED Black**, **Light** and **Dark**. Try each and a few accents. Turn **Background glow** off: does the light go, on the PC and the phone? The fold button left of Find anything is bigger. On Home, What happened sits under Ready to go live, with Mic and Phones beside them.
99. **Pages on the phone:** on a deck with two pages or more, swipe sideways on the keys or on the dots, or tap a dot. Does the page turn, and does its name show for a moment?
100. **Sound names:** open Sounds on the phone. Are the names big and bold, whole on up to two lines?

## Tell me

For each step: worked, or what you saw instead (a photo of the screen is best). Also: how much CPU and memory the PC app uses in Task Manager while streaming, and your phone's model and Android version.
