# Using the deck

![The deck on a phone](../img/deck.jpg)

- **Keys** show a picture, a name and, when it matters, a word: **Showing** for the scene viewers see now, **On** or **Muted** for your mic.
- A key lights up **only after OBS confirms** it. If OBS didn't do it, the key doesn't pretend. If OBS takes a moment, the key says what it's doing (**Switching…**, **Muting…**, **Hiding…**, **Showing…**); with no answer after 2 seconds it says **Didn't work**, then goes back to what OBS shows.
- **Pages**: swipe left and right, or tap a page's name at the top. The dots at the bottom show where you are. The phone remembers the page you were on, for each deck.
- **Decks**: tap the deck's name at the top right to switch to another one. See [Decks for every job](decks.html).
- **Press and hold** any other key to see what it does, without running it, and where to change it: keys change only on the PC, in **Edit deck**, so nobody else on your Wi-Fi can add one.
- **Hold keys**: **End stream** and **Leave** a call need a long press. A bar fills while you hold; let go early and nothing happens.
- **Number keys** show a live number. From OBS: the time live, dropped frames (with the share of all frames), the sending speed (kbps), OBS's processor use (as OBS says it) and the clips saved this stream. They show dashes (– –) until OBS says the stream is live and sends the number; the speed needs two looks, about 2 seconds. From your PC: **Processor**, **Graphics card** and **Memory**, as Task Manager shows them, live or not. The phone asks only while such a key is on screen. Add one in the editor like any key: type **number** in **Find an action**.
- **Keys with several steps** say how many they have ("4 steps") and, while running, which one: "Step 2 of 4". Panic stops them. See [Change your deck](edit-deck.html).
- **Folders** look like a small stack of cards and say how many keys they hold. Tap one to open it: its own pages, with **Back** first. Your phone's Back button closes it too.
- The bar at the bottom is the same on every page: **Mic**, **Undo** and **Panic**, plus up to two keys you pin there, like **Clip**. It shows on decks that use OBS or pin keys; a deck for Discord or work gets the whole screen (change it per deck in the editor). Mic lives only here, so it takes no space among your keys. Turn the phone on its side and the bar moves to the right edge, with Panic at the bottom corner, so the keys get the height: five across, two rows.
- A page with more keys than fit fades at the bottom: scroll down for the rest. It shows when OBS is open, or on a deck with OBS keys.
- Short messages at the bottom say what happened: "Switched to Gameplay", "Clip saved", "Teams isn't open".

## Levels

![Levels on the phone: your mic and desktop sound, each with a dial](../img/levels.jpg)

Tap **Levels** for your mic and desktop sound. Each has **−**, **+**, **Mute** and a dial: drag along it and the phone ticks once a step; let go and the new level goes to OBS. Pick the step: **Fine** (1%), **Normal** (5%) or **Fast** (10%). The number changes only once OBS confirms it.

**A key for an app that isn't open**, like Teams, Zoom, Discord or DaVinci Resolve, is dimmed and says **Open Teams** (or that app's name) until you open it on the PC. Keys for Meet and Slides in a web browser are never dimmed, as the app can't see which tab is open.

**A volume slider key** does the same for any sound in OBS (music, a game, a friend on Discord): the key is a bar, filled up to its volume, or grey while muted. On the phone, drag up or down on the key: the fill follows your finger in steps of 5, with a light tick a step, and slide your finger 56 dp to the side for steps of 1. Dragging up a muted sound unmutes it at the new level. A tap opens its dial, **−**, **+** and **Mute**. On the PC's deck, drag the bar with the mouse, or turn the wheel over it for steps of 5; a click mutes or unmutes it. The bar never moves under your finger, and once you let go it shows what OBS reads back. Windows' own volume and a program's volume keys work the same way. Add one in Edit deck › OBS › **Volume slider**. Lights have bar keys too: **Light level bar** and **Light warmth bar** for the Elgato light, **Hue level bar** and **Hue warmth bar** for a Hue room. Level 0 turns the light off, the key's button turns it on or off, and the warmth bar is drawn in the light's own colour, candle-warm at the bottom to daylight-cool at the top. A light that doesn't answer says **No answer**, and a light without white tones shows a dash. On the phone, a light bar's dial has **Dimmer**, **Brighter** and **Turn on** or **Turn off**. **Transition length bar** (Edit deck › OBS) sets how long OBS's scene transition lasts, from 50 ms at the bottom to about 2 seconds at the top, and shows what OBS says; Cut has no length, so the key says **No length**. Its dial has **Shorter** and **Longer**, and a click on the PC says the length. A running timer key fills as a bar that empties as the time goes, and turns red once it's over, on the phone and the PC's deck. A volume slider for a sound OBS doesn't have shows a dash. **Mute all sounds** (Edit deck › OBS) mutes OBS's mic and desktop sounds at once, each keeping its level, and a second press unmutes them. Some things no app reports, like an editor's timeline zoom: for those, **Up and down bar** (Edit deck › This PC) shows a dash in the middle and presses one shortcut each step down and another each step up, so a drag of two steps up presses the up shortcut twice. Its dial on the phone has **Down** and **Up**, and on the PC each notch of the wheel is one step. The Editing deck has two: **Zoom** for Resolve's timeline and **Speed** for its J and L.

**How a bar key feels** is set once in Edit deck, on the key: **Steps** (1, 5 or 10 a step or a wheel notch), **Finger travel** (Short reaches the top in less of a drag, Long in more), **Saved level** (a stronger tick there as a drag passes it), **Send only when I let go** (for an app that can't keep up with a drag), **Keys tall** (1, 2 or 3 keys tall on phones and tablets; the keys after it fill the places beside it) and, for a sound, **What a tap does** (open **−** and **+**, or mute and unmute). On the watch, tap a bar key, then turn the crown: each click is one step, until you tap it again.

**A countdown key** on the phone lists **5** to **120 minutes** when it isn't running: tap a length, then **Start**. A tap while it runs stops it, and its own minutes come back. On the PC a click starts it for the minutes set in Edit deck.

## Show plan and timers

![The show plan on the phone: the part running, its time left, and Next](../img/plan.jpg)

Tap **Plan** at the top. **Add a part** for each part of your show, with its name, its minutes (**−** and **+**) and, if you like, the scene it goes on air with. **Start the show** and the big clock counts down the part. The phone buzzes at one minute left and when time's up; after that it shows **Over by …** in red. **Next** goes to the next part and puts its scene on air (the deck shows it once OBS says so); on the last part it says **Done**. While the show runs, the Plan button shows the time left.

**Break** puts your break scene on air: the first scene in OBS named BRB, Break or Be right back (no such scene, no Break button). **I'm back** puts back the scene that was on before.

**Reminder** buzzes every 15, 30 or 60 minutes: drink water, look at chat, stretch. Keep the app open: the phone buzzes only while it shows the deck.

The plan is kept on the PC, so every phone shows the same part. Make or change it on any phone, or on the PC in **Streaming › Show plan**, where **Start the show**, **Next part** and **Stop** run it too. With no plan yet, the PC offers three to start from: **Just chatting**, **Gaming night** and **Podcast**; each part takes the scene of the same name when OBS has one, and every part can be changed after. The reminder stays on each phone. Two keys work with it (add them in **Edit deck**, under OBS):

- **Show plan: next part** starts the plan, then moves on a part, and shows the part and its time left.
- **Break with a timer** puts your break scene on air and counts down the minutes you set; press it again to come back to the scene you left.

## Your own words on a key

Under **Timers and counters** in Edit deck: a **Words on a key** key shows words you name, like *Guest* or *Round*. A **Set words** key (or a step in a routine or a key with several steps) puts words on every key with that name: "Guest: Riya", "Round 3", "Back at {time}". Empty words clear it. The words stay until the app closes. An **Add to a value** key counts instead: each press adds 1 (or the number you give, like -1) to the value with that name, so a *Round* key goes 1, 2, 3. In a key with several steps, an **Only if a value…** step lets the steps after it run only when a value is, is not, is more than or is less than something, like *Round is more than 2*.

## Preview

Tap **Preview** at the top (while OBS is open) to see what viewers see: a small picture of the scene on air, new about every 2 seconds, only while the page is open. Tap **Preview** again for your keys.

**Preview first** (OBS's Studio Mode) lets you get a scene ready before viewers see it. Turn it **On**, tap a scene to put it in Preview, check its picture, then tap **On air →** to send it out with OBS's own transition. **Next →** puts the following scene in Preview. With more than one transition in OBS, pick the one **On air** uses (Fade, Cut and so on); it shows as chosen once OBS says so. Turn it **Off** to go back to switching straight away. The names always come from OBS: the page never shows a scene as ready or on air before OBS says so.

Key size, bigger text, Panic on the left and high contrast are under the round **sliders** button at the top: see [Make it yours](make-it-yours.html).

If the phone shows **OBS is closed**, open OBS; the deck comes back by itself. If it shows **Lost the PC**, check the app is running and you're on the same Wi-Fi.
