# Panic and Undo

**Panic** hides everything at once: by default it mutes your mic, hides your camera and cuts to your break scene. **Undo** puts back exactly what was on before.

![After Panic](../img/panic.jpg)

Panic is everywhere:

- the red **Panic** key on the phone;
- **Ctrl+Alt+P** on the laptop keyboard (Undo: **Ctrl+Alt+U**), from any window;
- the tray icon's menu;
- the [panel inside OBS](obs-panel.html).

Choose what Panic does in **Settings › Panic** on the laptop: the safe scene it cuts to, and whether it mutes your mic and desktop sound.

## On the phone

Tap **Panic** and a sheet lists each thing it hides: **Cut to BRB**, **Muted Mic/Aux**, **Hid Webcam**. A line says **Done** with a tick only once OBS has answered for it; until then the sheet says **Hiding…**.

- **Bring back** on a line puts back that one thing and leaves the rest hidden. Your camera can come back while your mic stays muted.
- If something didn't hide, its line says **Didn't work** with a cross and why (a source renamed in OBS, say). **Try again** retries only those lines; what already hid stays hidden.
- **Undo all** puts back everything that's still hidden, exactly as it was.
- **Done** closes the sheet. **Undo** stays in the bar at the bottom.

## Ask first

Panic hides on one tap. If you'd rather your phone asked **Hide the stream now?** first, turn on **Ask first on phones** in **Settings › Panic**. It's off to start with, because in a hurry one tap is safest. Ctrl+Alt+P, the tray and the panel inside OBS never ask.
