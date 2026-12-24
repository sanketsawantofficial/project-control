# Before you go live

When you press a key that starts the stream, {{APP_NAME}} first checks what would embarrass you on stream. If something's wrong, your phone says so, and the stream waits.

![Before you go live, on the phone: the replay buffer is off, with Start it, Go live anyway and Not now](../img/check.jpg)

## What it checks

- **Practice mode**: you're on the stand-in OBS, not your real one.
- **Your mic**: muted (**Unmute** puts it on), not set up in OBS, or no sound from it for 30 seconds.
- **The scene on air**: your break scene (the one Panic cuts to) is on air.
- **The replay buffer**, if your deck has a Clip key: off (**Start it**), or not set up in OBS.
- **Recording space**: how much room is left where OBS records, if your deck records or saves clips. Under 2 GB it's a problem: a recording or clip may stop.
- **Mic Guard**: off (**Turn on**).
- **Test my mic**, on the phone: say a few words for 5 seconds and it tells you whether you sound good, quiet or too loud. Only OBS's level is read; nothing is recorded.

Problems come first. What passed is folded away under **Checks passed**: tap it to see the list.

- Tap a fix and the list updates.
- **Fix the safe ones** does every fix that can't put anything on air (unmute, start the replay buffer, turn on Mic Guard) at once, when there are two or more. It says how many worked; the rest stay on the list for you.
- When it says **All clear**, press **Go live**. Or press **Go live anyway**: it's always your call.
- **Not now** closes it and nothing starts.

A reminder sits under the list: turn on **Do not disturb** in Windows, so pop-ups don't show on stream. The app can't see that setting, so it only reminds you.

If OBS is closed, the phone says so and offers nothing to start.

## The countdown

Under the list, **Count down** sets how long the phone counts before going live: **Off**, **3 s**, **5 s** or **10 s** (3 s to start). Each phone remembers its own.

While it counts, a big **Cancel** stops it: OBS hasn't been asked anything yet, so nothing needs taking back. At zero the phone asks OBS to start, says **Going live…**, and shows **On air** only once OBS says the stream started.

## On the PC

**Home** shows the same list while OBS is open and you're off air, with every check that passed ticked, and the same fixes as buttons. With two or more safe fixes, one **Fix the safe ones** button does them all.

**Settings › Before you go live › Count down first** sets the PC's own countdown: **Off** (to start), **3**, **5** or **10 seconds**. **Go live** on Home then counts down with **Cancel** (or Esc) before asking OBS to start.

While you're live, **End stream** beside the time on Home ends it, and asks first. A key that you hold on the phone, like End stream or Shut down, asks first when you click it on the PC.

## Keys with several steps

A **Go live** key that unmutes your mic and then starts the stream passes the check, because the check happens at the step that starts the stream. If that step is held back, the phone says which step stopped and shows what to fix.

Nothing here reads more than what OBS already tells the app: it's instant, and nothing is recorded.
