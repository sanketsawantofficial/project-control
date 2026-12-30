# Mic Guard

Mic Guard watches your mic's level. If you talk while it's muted, your phone turns red and buzzes, before your viewers notice. Nothing is recorded: only the level is read. The PC makes no sound: OBS could broadcast it.

It works with OBS open (OBS's mic and mute) and with OBS closed (Windows' own mic and mute, so a muted call counts too).

![Mic Guard on the phone](../img/mic-guard.jpg)

On the warning:

- **Unmute** unmutes the mic. It says **Unmuting…** until OBS confirms the mic is on; if OBS doesn't, the phone says it didn't work.
- **I meant it** keeps it quiet until you next unmute.
- **Pause 10 min** keeps Mic Guard quiet for 10 minutes, then it turns back on by itself. The phone says until when, with **Turn on now**; the PC's Home says it too, and the check before you go live names it.
- **Your voice right now:** while the warning shows, a bar and a word (No sound, Quiet, Talking) move as you speak. A sound level only; nothing is recorded.

## In a call

With OBS closed, Mic Guard follows Windows' own mute. If Teams or Zoom is open on the PC, the warning says **You're talking while muted in your call**, names the app, and the button reads **Unmute in Teams** (or Zoom). It unmutes Windows' mic, the same as **Mic everywhere**. It can't see a call app's own mute button yet: it works when you mute with Mic everywhere.

## A silent mic

While you're live, a mic that has been **silent for 2 minutes** gets a calm warning with two checks: **Is the mic cable in?** and **Is the right mic picked in OBS?**

- **Check again** says **Listening…**: say something. The warning goes as soon as OBS hears your mic; after 10 seconds without a sound it says **Didn't work**, with **Try again**.
- **Open mic settings** opens your mic's settings window in OBS, on the PC, so you can pick the right device. Nothing on the stream changes.
- **I'm quiet on purpose** keeps this warning away for 5 minutes. Talking while muted still warns.

## A mic that's too loud

While you're live, a mic that keeps hitting the top of its scale crackles for your viewers. Mic Guard says **Your mic is too loud and may crackle**: turn it down on the mic or in Windows. One laugh or shout doesn't count. The warning goes by itself after 15 seconds without a hit, and the next one waits 5 minutes.

## Set it for your mic

In the PC app, open **Settings › Mic Guard**: pick the mic to watch (left alone, it is the one in OBS's audio settings, or else the mic you added to your scenes), how long before it warns, and how loud counts as talking. **Try it: say something** shows your level against the line as you talk.

You can switch Mic Guard off there too. It stays free, always.
