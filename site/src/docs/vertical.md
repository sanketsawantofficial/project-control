# Vertical streams

Streaming to TikTok, YouTube Shorts or Instagram in 9:16 at the same time as your normal stream? {{APP_NAME}} works with the **Aitum Vertical** plugin for OBS, which adds a vertical canvas with its own scenes.

![The Vertical page on the phone: vertical scenes, a clip key and Vertical live](../img/vertical.jpg)

## What you get

- **Vertical scenes as keys**: tap one and the vertical canvas switches. It lights up **Showing** once the plugin confirms it.
- **Vertical: go live** and **Vertical: end stream** (a long press), with the same [check before you go live](before-live.html).
- **Vertical: record on/off** and **Vertical: save a clip** (the plugin's replay buffer, called Backtrack).
- At the top of the phone, next to the scene on air: **Vertical off air**, or **Vertical live 12:34** and **Rec**, as the plugin reports them.

## Set it up

1. Install the Aitum Vertical plugin in OBS and set up its vertical scenes.
2. Open {{APP_NAME}}. A new deck from OBS gets a **Vertical** page by itself.
3. Already have a deck? Open **Deck** in the laptop app: vertical scenes without keys are listed, and **Add them** puts them on a **Vertical** page. Or add keys by hand: **Edit deck**, then **What it does › Vertical stream**.

## Good to know

- Your mic and Mic Guard are shared with the main stream. Panic acts on the main canvas.
- Going live on the vertical stream alone counts as live: **On air** and its time, Mic Guard's silent-mic warning, marks, the recap, decks that come up while live and the routines that start when you go live all follow it. The phone's top line says **On air (vertical)** with the vertical scene. A scene key still says **On air** only for its own stream.
- After the stream, the vertical stream gets its own [chapters](after-the-stream.html) and its own bar on Home's **Last stream** card. Its clips are counted with the rest.
- With only the vertical stream live, a **Number: sending speed** or **Number: dropped frames** key on the phone says **Not shared**: the plugin doesn't share those figures. **Number: time live** counts from when the app saw it go live.
- If your whole OBS canvas is vertical (1080×1920), you don't need the plugin: your normal scenes are your vertical scenes.
- {{APP_NAME}} talks to the plugin through OBS's own remote control, the same way as for everything else. Nothing extra to set up.
