# Mic Guard

Mic Guard watches your mic's level. If you talk while it's muted, your phone turns red and buzzes, before your viewers notice. Nothing is recorded: only the level is read. The laptop makes no sound: OBS could broadcast it.

It works with OBS open (OBS's mic and mute) and with OBS closed (Windows' own mic and mute, so a muted call counts too).

![Mic Guard on the phone](../img/mic-guard.jpg)

On the warning:

- **Unmute** unmutes the mic. It says **Unmuting…** until OBS confirms the mic is on; if OBS doesn't, the phone says it didn't work.
- **I meant it** keeps it quiet until you next unmute.
- **Pause 10 min** keeps Mic Guard quiet for 10 minutes, then it turns back on by itself. The phone says until when, with **Turn on now**; the laptop's Home says it too, and the check before you go live names it.

While you're live, a mic that has been **silent for 2 minutes** gets a calm warning: is it plugged in? **Open mic settings** opens your mic's settings window in OBS, on the PC, so you can pick the right device. Nothing on the stream changes.

## Set it for your mic

In the laptop app, open **Settings › Mic Guard**: pick the mic to watch, how long before it warns, and how loud counts as talking. **Try it: say something** shows your level against the line as you talk.

You can switch Mic Guard off there too. It stays free, always.
