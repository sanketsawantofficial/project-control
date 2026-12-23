# Sound board

Your own sound effects, one tap away on your phone: a laugh, an air horn, a drum roll, your own catchphrase. Your sound files stay on your PC.

## Add sounds

1. In the PC app, open **Sounds**.
2. Press **Add a sound** and pick an MP3, WAV, OGG, M4A or FLAC file (15 MB at most).
3. The two view buttons at the top right show the page as **pads** (big squares: click one to play it) or a **list** (each sound with its settings).
4. On a pad, **⋯** opens Rename, Louder, Quieter, More settings and Remove. In the list, each sound has **Play**, a volume slider (steps of 5) and **More**. **More** holds its name, group, **Move up**, **Move down** and **Remove**.

## A sound's settings (More)

- **Name**: type a new name and press Enter.
- **Group**: type a name such as Memes or Music and press Enter. On the phone, groups show as buttons above the sounds, with **All** first. Empty the box to take it out of its group.
- **On phones**: turn it off and the sound stays off the phones' Sounds page; the PC can still play it.
- **Starts at**: skip the start of the file, in steps of a tenth of a second or a second.
- **Plays for**: the whole sound, or only a few seconds from where it starts (1 to 60 s). **Shorter** and **Longer** step through them.
- **Fade in and out**: the sound comes up over half a second and goes down the same way at its end. Into OBS only: on the PC's speakers it plays as it is.

## Two sounds at once

**Play both** (in **Sound settings**, the sliders button at the top of the Sounds page): turn it on and a sound tapped while another plays joins it, so both play. Off, the new sound stops the first. Tapping the same sound twice quickly plays it once.

**Quieter music while a sound plays** (also in Sound settings): turn it on and OBS's desktop sound (where your music usually is) goes down to a third of its volume while a board sound plays, and back once none plays. It works only when sounds play into OBS, not in Test mode. If the app closes mid-sound, set the desktop sound back in OBS's mixer.

## Volume

- **Volume** at the top is the master (drag the slider, or − and +): every sound plays at its own volume times this one. Turn it down and every sound is quieter, while a quiet sound stays quieter than a loud one.
- Both move in steps of 5. A change reaches the next sound you play.
- **Stop all sounds** stops every sound playing now.
- Set the volume here, not with OBS's own slider for the sound source: the app sets that slider again every time a sound plays.

Use sounds you made or have the right to use. The app never comes with meme or copyrighted sounds.

## Play them from your phone

Tap **Sounds** at the top. Tap a sound and it says **Starting…**, then **Playing** once OBS says it started. While it plays, **Now playing** names it, with **Stop all**. If the sound plays on your PC's speakers instead of into OBS, OBS can't confirm it, so the phone shows only the PC's answer. No sounds yet? The page says where to add them on your PC.

**Test mode** lets you check a sound before viewers hear it: tap **Test mode** on the phone's Sounds page and sounds play only in your headphones (through OBS's monitoring), with a banner while it's on. **Turn off** puts them back on stream. Restarting the PC app always turns Test mode off.

## Sounds on your own keys

In **Edit deck › Add a key**, search for "sound":

- **Play from the sound board** plays one of your sounds, at its own volume and where your sounds play. The key says **Playing** while it does.
- **Play a random sound** picks a different one each time, from every sound or one group.
- **Stop all sounds** stops everything playing.
- **Play a sound file** plays any file on the PC, without adding it here first.

## Where sounds play

Pick in **Sounds › Settings › Where sounds play**: **Stream**, **Into my mic** or **Only here**.

| Choice | What happens |
| --- | --- |
| **Stream** (the start) | The app adds one sound source to the scene on air, the first time a sound plays in that scene. Viewers hear it, and so do you (OBS plays it to your headphones too). No desktop audio capture needed |
| **Into my mic** | Like Into OBS, and people in Discord or a call hear them too, through a free virtual cable |
| **Only here** | Plays like any other sound on the PC. Viewers hear it only if OBS captures your desktop audio |

Without OBS open, sounds play on the PC's speakers.

### Into my mic

A call app can't hear OBS by itself, so the sounds go through a virtual cable: a pretend speaker whose sound comes out of a pretend mic. When you pick **Into my mic**, the app asks OBS whether this PC has one.

- **None yet**: **Set it up** opens VB-Audio's page for its free CABLE. Install it, restart the PC, then **Check again**.
- **Found**: the app shows three steps, done once. In OBS, **Settings › Audio › Monitoring Device**: pick **CABLE Input**. On your mic in OBS, **Advanced Audio Properties**: pick **Monitor and Output**, so your voice goes through the cable too. In Discord or your call app, pick **CABLE Output** as the mic.

With OBS closed, the app can't look, and says so. It looks again each time OBS opens.
