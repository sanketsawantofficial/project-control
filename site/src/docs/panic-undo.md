# Panic and Undo

**Panic** hides everything at once: by default it mutes your mic, hides your camera and cuts to your break scene. **Undo** puts back exactly what was on before.

![After Panic](../img/panic.jpg)

Panic is everywhere:

- the red **Panic** key on the phone;
- **Ctrl+Alt+P** on the PC keyboard (Undo: **Ctrl+Alt+U**), from any window;
- the tray icon's menu;
- the [deck in a web browser](connect-phone.html);
- the [panel inside OBS](obs-panel.html).

Choose what Panic does in **Edit deck**: click **Panic** on the phone's bar, like any key, and its panel opens beside the page. It shows Panic as it really runs, numbered, in two groups:

- **At once:** cut to the safe scene, mute the mic, mute desktop sound, and any sources you added to hide, show or mute. These happen together, and **Undo** puts them back. The scene and the mics can be switched off but stay in the list. When no safe scene is picked and OBS has a scene called something like BRB, Break or Starting, the app suggests it with **Use**; it's never picked for you.
- **Then, one by one:** anything else you added, in its order. **Up** and **Down** change the order; **Remove** takes a step out.

## On the phone

Tap **Panic** and a sheet lists each thing it hides: **Cut to BRB**, **Muted Mic/Aux**, **Hid Webcam**. A line says **Done** with a tick only once OBS has answered for it; until then the sheet says **Hiding…**.

- **Bring back** on a line puts back that one thing and leaves the rest hidden. Your camera can come back while your mic stays muted.
- If something didn't hide, its line says **Didn't work** with a cross and why (a source renamed in OBS, say). **Try again** retries only those lines; what already hid stays hidden.
- **Undo all** puts back everything that's still hidden, exactly as it was.
- On the PC, **Undo Panic** shows above the keys on the **Deck** page, and Home has **Undo** too.
- **Done** closes the sheet. **Undo** stays in the bar at the bottom.

After you close the sheet, a strip at the top of the deck says what's **Still hidden**, until it's all back.

In the phone's **Look**, you can let **both volume buttons, pressed together** run Panic while the app is open. It's off until you turn it on.

While you're live, the sheet also has **Hold to end the stream**: keep your finger on it until its bar fills (about a second and a half). A quick tap does nothing, so it can't end a stream by mistake. It ends only once OBS says the stream stopped.

## More steps

In Panic's panel, **Add a step** gives Panic more to do after it hides: cut the **vertical stream** to its own safe scene, stop the recording or the stream, mute every mic, save a clip, mark a chapter, play a sound, set the desk sign, switch a Streamlabs scene, mute a Voicemeeter strip, or wait a moment. Pick the step, then its scene or source from OBS's own list (typed in, when OBS is closed), and press **Add**. It lands in the group it really runs in. **Undo** puts back only what Panic hid (the scene, mics and sources); it doesn't restart a stream or recording.

## Ask first

Panic hides on one tap. If you'd rather your phone asked first, turn on **Ask first on phones** in Panic's panel (click Panic on the Deck page). It's off to start with, because in a hurry one tap is safest. Ctrl+Alt+P, the tray and the panel inside OBS never ask.

With Ask first on, the phone asks **Pick what to hide**: **Hide everything**, or just one part: **Mute mic**, **Hide camera**, **Switch to BRB** (your safe scene) or **Mute all sound**. One tap does it. Each part does only what Panic already does in Settings: if Panic doesn't mute the mic, **Mute mic** says so instead of guessing.

## When OBS is closed

If you stream from vMix or Streamlabs Desktop instead, set it up in **Settings › Other apps** with **Panic's safe input** (vMix) or **Panic's safe scene** (Streamlabs). The app asks each one every 5 seconds whether it's live; a live one counts as **On air**. While OBS is closed, Panic cuts each live app to its safe scene and says what it did. An app that's live without a safe scene set is named, so you know Panic couldn't hide it. Mic muting and Undo work through OBS only.
