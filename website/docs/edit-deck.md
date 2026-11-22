# Change your deck

Your decks are changed in the laptop app, never on the phone. That way nobody else on your Wi-Fi can add keys that open apps or press shortcuts.

## Your decks

On the laptop app's **Deck** page, your decks are at the top.

- Click a deck's name to put it on your phone.
- **Click a key** to run it, just like tapping it on the phone.
- **New deck** adds a ready-made one: Meetings, Work, Presenting and more. See [Decks for every job](decks.html).
- The pencil renames the deck in use; the bin removes it. There's always at least one deck.
- **Pages on the phone** shows the swipe order on your phone. **Sounds** and **Chat** are pages the app adds (Sounds when you have sounds, Chat when live chat is set up): move them left or right, or **Hide** them on this deck.

## Keys and pages

1. Press **Edit deck**. You change the deck in use; the others stay as they are.
2. Click a key to change it: its name, and what it does. Scenes and sources come straight from OBS. **Save key** (bottom right of the key's panel) keeps the change.
3. **Pin a key to the bottom bar**: drag it onto **Bottom bar on the phone** under your keys, or click it and press **Pin to the bottom bar**. Up to two, beside Mic, Undo and Panic, on every page. **Unpin** puts it back. Drag one pinned key onto the other to swap them. **On this deck**: **Automatic** (shown on decks with OBS keys or pinned keys), **Always show** or **Hide**.
4. **+ Add key** adds one. **Drag a key** to a new place; drop it on another page's name to move it to that page. **←** and **→** also move a key. **Delete key** removes it.
5. **Add page**, **Rename page** and **Delete page** look after pages.
   **Select keys** lets you pick several keys on a page, then give them one colour, move them to another page, or delete them together.
6. Under the keys, choose what **Panic** does. One Panic for all your decks.
7. **Try it** runs the key you're changing right now, on this laptop, so you can check it before saving.
8. Press **Save deck** at the top. Your phone shows the new deck at once. **Cancel** throws the changes away.

![The deck editor](../img/app-deck.jpg)

If something can't work (a website that isn't `https://`, a missing scene), the app says what and doesn't save until it's fixed.

**New scenes in OBS?** The Deck page lists scenes that have no key yet ("3 scenes in OBS have no key yet"). **Add them** puts a key for each after your other scene keys; **Not these** hides the list. A new deck from OBS gets every scene: with more than 9, they get pages of their own ("Scenes", "Scenes 2") and Cam goes on "Controls". Mic is always on the bottom bar, so it gets no key, and Clip is pinned beside it.

## Find a key

On a big deck, press **Edit deck** and type in **Find a key** above the pages: a key's name, a scene, an app or what it does. Click a result (or press Enter for the first) and its page opens, with the key lit up, even inside a folder.

## Keys with several steps

One tap can run several things in order: a **Go live** key that switches to your starting scene, waits 3 seconds, unmutes your mic and starts the stream.

1. In **Edit deck**, click a key and choose **Several steps** under **Type**.
2. **+ Add step** adds the next thing it does; pick it under **What it does**. **+ Add wait** adds a pause of 0.1 to 30 seconds.
3. Click a step in the list to change it. **↑** and **↓** move it; **✕** removes it.
4. Press **Save key**, then **Save deck**.

![A Go live key running on the phone: Step 2 of 4, waiting](../img/steps.jpg)

On the phone the key says how many steps it has, and while it runs, which one: "Step 2 of 4 · waiting". If a step can't be done (OBS is closed, Teams isn't open), the rest are skipped and the phone says which step stopped. **Panic stops a key that's still running**, so nothing it had left to do can undo Panic. A key that ends the stream needs a long press, like **End stream**.

## Two-way keys

One key, two jobs that take turns: the first tap does one thing, the next tap the other. **Mute Discord**, then **Unmute Discord**; **Music**, then **Back to the call**.

1. In **Edit deck**, click a key with one action and tick **Two-way: the next tap does something else**.
2. **Second tap** shows what the other tap does: pick it under **What it does**, and give it a name. **First tap** goes back to the first job.
3. **Save key**, then **Save deck**.

On the phone the key shows the job its next tap does, with the other one underneath ("Then: Unmute Discord"). The laptop keeps count of the turns, so every phone shows the same. A tap that fails keeps its turn.

## Folders

A folder is a key that opens its own pages of keys: a soundboard, your Zoom keys, the shortcuts you use less often. On the phone, a folder opens with **Back** as its first key.

1. In **Edit deck**, click a key (or **+ Add key**) and choose **Folder** under **Type**. Name it.
2. Press **Open folder ›**. You're now inside it: **+ Add key**, **+ Add page**, and the rest work as on the deck.
3. **‹ Back** above the keys returns to the deck. Press **Save deck** when you're done.

Folders hold up to 10 pages, and can't hold other folders, so you're never more than one tap from home. Out of **Edit deck**, click a folder to see what's in it.

![Inside a folder on the phone: Back first, then its keys](../img/folder.jpg)

## Start a deck from scratch

**+ Add a deck** › **My deck** adds an empty deck to fill with your own keys, folders and steps. Add as many as you like ("My deck 2").

## What a key can do

- **OBS**: switch scene, mute, show or hide a source, save a clip, start and stop recording, go live, end the stream; volume up and down; a filter on or off (picked from the source's own filters); Studio Mode on or off and its transition; the virtual camera on or off; pause recording; and **Mark this moment**, a chapter mark in the recording to find later (OBS 30.2 or newer, recording as Hybrid MP4).
- **This laptop**: play a sound, music and volume keys, press a shortcut, type a text, open an app, a file, a folder or a website, lock the laptop.
- **Work**: copy, paste, cut, undo, redo, select all, save, find; new, close and reopen tabs; switch app, task view, show the desktop, screenshot, clipboard history, emoji, File Explorer; Slack's jump, unreads, status and huddle.
- **Meetings**: mute, camera, raise hand, share, chat and leave, for Teams, Zoom and Google Meet.
- **Presenting**: start the slideshow (or from this slide), next, previous, black screen, end.
- **Gaming**: Discord mute and deafen.
- **Vertical stream** (with the Aitum Vertical plugin): switch vertical scene, go live, end, record, save a clip. See [Vertical streams](vertical.html).
- **Steps**: wait, between the steps of a key with several steps.

The editor says what each one presses, under **What it does**. More are coming: see [Coming soon](coming-soon.html).
