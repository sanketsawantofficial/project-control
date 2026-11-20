# Try the app

The first usable deck. About 15 minutes. Tell Claude what happened at each step, especially anything that looks wrong.

## Before you start

- Python 3.13 on the laptop (the same as for stage 1).
- In the project folder, once: `python -m pip install -r requirements.txt`

## Without OBS first (5 minutes)

1. In the project folder, run `python -m project_control --fake-obs`
2. A Setup page opens in your browser. Press **Show QR code**.
3. Scan the QR code with the phone's camera. The phone must be on the same Wi-Fi.
4. Tap a scene key. It should turn green and say "On air".
5. Tap **Panic**, then **Undo**.
6. Close the window (or press Ctrl+C) to stop. The stand-in keeps its own deck, so your real one starts fresh from OBS.

## With OBS (10 minutes)

1. Open OBS. Tools › WebSocket Server Settings › tick **Enable WebSocket server**.
2. Run `python -m project_control`
3. The first time, it builds a deck from your OBS scenes. Pair the phone as above.
4. Try each key. Watch OBS: the phone should only light a key after OBS has changed.
5. Press **Ctrl+Alt+P** on the laptop keyboard: Panic. **Ctrl+Alt+U**: Undo.
6. Right-click the tray icon (bottom right): try Open Setup, Panic, Undo.
7. Mute your mic in OBS and talk for 3 seconds: the phone should turn red and buzz. Tap **Unmute now**.
8. Close OBS: the phone should say OBS is closed. Open OBS again: the deck should come back by itself.

## Tell Claude

- Anything that didn't happen as written above.
- Mic Guard: did it warn when you talked muted? Did it warn when you didn't talk (false alarm)?
- How Panic felt: did everything hide at once?
- The phone model, and its Chrome version (Chrome › Settings › About Chrome).
