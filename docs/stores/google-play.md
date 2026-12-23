# Google Play: bundle, texts and answers

Everything for the phone app's store page, ready to copy. The rules were read on Google's own pages on 23 December 2026. Only the owner opens the account, answers for the app and presses Submit. The signing key comes first: [release-key.md](../release-key.md).

## What a new personal account needs

- **$25, once**, a Google account and a government ID.
- **Your legal name is shown to everyone.** On a personal account Google Play shows your legal name, your country and a developer email. It adds your full address if the app ever earns money ([Google's page](https://support.google.com/googleplay/android-developer/answer/13628312)). Plan 8.7 keeps your own name off the product, so decide this first. An organisation account shows the organisation instead, but needs a registered one with a D-U-N-S number.
- **12 testers for 14 days in a row** before the app can be public ([Google's page](https://support.google.com/googleplay/android-developer/answer/14151465)). Someone who leaves and comes back starts again at day 1. Invite about 20, so that 12 are left.
- **Android 16 (API level 36) or higher** as the target, since 31 August 2026 ([Google's page](https://developer.android.com/google/play/requirements/target-sdk)). The phone app targets 36 and the watch app 36, over the 35 that watches need.

## The owner's steps

1. Open a personal developer account at `play.google.com/console`. Pay the $25 and prove who you are.
2. **Create app:** KreZ Control, English (United Kingdom), App, Free. The package name is `com.imarjja.krezcontrol`.
3. Before the first upload, open **Test and release › App integrity › App signing**, choose to give your own key, and follow the page. It has you run a small Java program of Google's on your laptop with `release.p12`. This keeps the website's app and Google Play's app the same to a phone. The key and password stay on your laptop; only the file that program makes goes to Google.
4. Fill in **App content** with the answers below, and the store page with the texts below.
5. **Closed testing › Create track.** Add the testers' Google email addresses as a list, and your contact email for feedback.
6. Upload the `-phone-` bundle from **for-google-play** on GitHub (Actions › Builds, the release's run). Leave the watch bundle for later: it needs its own track.
7. Send the closed test for review. When its link works, send it to the testers. It can take some hours.
8. After 14 days with 12 people in, press **Apply for production** and answer with what [the test plan](https://krez-control.netlify.app/docs/testing.html) collected.

## The bundle

`builds.yml` makes `-phone-` and `-watch-` bundles with every release, from the same code, build number and key as the website's apps, and keeps them for 30 days. Tried on GitHub on 23 December 2026 with a throwaway key:

- Both are signed with the key they were given, and the check stops a build that isn't.
- The phone app's only native library is lined up for phones with 16 KB memory pages.
- Android Lint finds no error. Nothing was uploaded to Google, so Google's own checks haven't run.

**Next August:** Google will ask for a newer target again. From Android 17 (API level 37) the app must ask people for the local network before it can find the PC ([Google's page](https://developer.android.com/privacy-and-security/local-network-permission)). Today it doesn't have to.

## Texts to paste

**App name** (30 at most): `KreZ Control`

**Short description** (80 at most)

```
Your phone as a deck of keys for your PC, with a safety net for live streams
```

**Full description** (4,000 at most)

```
KreZ Control turns this phone into a control deck for your Windows PC. Press a key here, and the PC does it.

You need the KreZ Control app on a Windows 10 or 11 PC, on the same Wi-Fi. Get it from krez-control.netlify.app. The streaming keys need OBS Studio 30 or newer. Without a PC you can look around with a sample deck.

FOR STREAMING
• Switch scenes, mute your mic, save a clip, start and stop. A key lights up only after OBS Studio says it worked.
• Panic: one key mutes your mic, hides your camera and cuts to your break scene. Undo puts back what was on.
• Mic Guard: start talking while your mic is muted, and this phone turns red and buzzes.
• The check before you go live says what to fix first.
• Twitch, YouTube and Kick chat in one list.

FOR WORK AND EVERYTHING ELSE
• Mute, camera and raise hand in Teams, Zoom, Google Meet and Discord.
• Open apps, files and websites, type a text you use often, control music and volume.
• A focus timer, a desk sign, and tablets with more keys.
• Home screen widgets and Quick Settings tiles.

EASY TO START
• Scan the code on your PC. No account, no cable.
• Android 6 and newer, so an old phone is fine.
• English and Hindi.

PRIVATE
• No ads and no tracking.
• The phone talks only to your PC, over your own Wi-Fi, encrypted.
• The camera is used only to scan the code.

KreZ Control is a test version. It works with OBS Studio and is not made by or affiliated with the OBS Project. The names of other apps are trademarks of their owners.
```

**Category:** Tools. **Tags:** the closest to remote control, productivity and streaming. **Contact email:** the owner's choice, shown to everyone. **Website:** `https://krez-control.netlify.app`. **Privacy policy:** `https://krez-control.netlify.app/privacy.html`.

## App content: draft answers

The owner answers these, because they are statements about the app.

| Section | Answer that fits the app today |
| --- | --- |
| Privacy policy | `https://krez-control.netlify.app/privacy.html` |
| App access | All of it works without a sign-in. Add this note: "Open the app and tap **See a sample deck first** to try it without a PC. To try it with one, install the Windows app from krez-control.netlify.app and scan the code under Phones › Add a phone." |
| Ads | No ads |
| Content rating | Utility. No violence, sex, drugs or gambling. If asked whether it shows words from other people: yes, the user's own live chat, read only |
| Target age | 18 and over, or 13 and over. Not children: the app isn't made for them, and choosing under 13 brings the Families rules |
| News, health, finance, government | No to each |
| Advertising ID | Not used |

### Data safety

Google counts data as collected when the app sends it off the phone. Data that is encrypted so only the sender and receiver can read it doesn't count ([Google's page](https://support.google.com/googleplay/android-developer/answer/10787469)).

| Question | Answer | Why |
| --- | --- | --- |
| Does the app collect or share any of the listed data? | **No** | Presses, names and settings go only to the user's own PC, encrypted. We have no server |
| Live chat | Not collected | The phone asks Twitch, YouTube or Kick for public chat of the channel the user typed, like a browser. It sends no account and no message |
| Camera | Not collected | The picture is read on the phone for the code and thrown away |
| Problem reports | Not collected | The app only opens Android's share sheet; the user picks where it goes |
| Is data encrypted on its way? | Yes | |

### Permission reasons

| Permission | What for |
| --- | --- |
| Camera | Scan the code on the PC. Asked for at the first scan; pairing works without it |
| Notifications | Show that you're on air, with Mute, Save clip and Stop |
| Foreground service, connected device | Keep the link to the PC while a stream is live |
| Internet, network state, Wi-Fi multicast | Reach the PC on the home network and find it again when its address changes |
| Vibrate | Buzz for Mic Guard and for a key that worked |

**Foreground service declaration** (App content › Foreground service permissions, type *connected device*)

```
What it does: while the user's stream is live, the app keeps its encrypted connection to the user's own PC, a device on the same network. The notification shows that the stream is on air and whether the mic is muted, with Mute, Save clip and Stop.
If it is put off or stopped: the phone can't warn the user that they are talking while muted, and the buttons stop working in the middle of a live stream.
How it starts: the user pairs the phone with the PC, then starts a stream. It ends when the stream ends or when the user presses Stop.
```

Google also asks for a link to a short video of this: open the paired app, start the stream, show the notification, press Mute, end the stream. An unlisted YouTube video is enough.

## Pictures

In [pictures/google](pictures/google). No phone frames, prices or "free" in them, because Google's rules for pictures say so ([Google's page](https://support.google.com/googleplay/android-developer/answer/9866151)).

| What | File | Size |
| --- | --- | --- |
| Icon | `icon-512.png` | 512 × 512 |
| Feature graphic | `feature.png` | 1024 × 500 |
| 1 | `1-deck.png`: Keys for everything you do live | 1080 × 1920 |
| 2 | `2-panic.png`: One key hides everything | 1080 × 1920 |
| 3 | `3-mic-guard.png`: Muted and talking? You'll know | 1080 × 1920 |
| 4 | `4-check.png`: What to fix before you go live | 1080 × 1920 |
| 5 | `5-chat.png`: Twitch, YouTube and Kick in one chat | 1080 × 1920 |
| 6 | `6-meetings.png`: Mute the call without finding the window | 1080 × 1920 |
| 7 | `7-work.png`: Your PC's shortcuts under your thumb | 1080 × 1920 |
| 8 | `8-pair.png`: Scan once, and you're paired | 1080 × 1920 |

Tablet pictures are optional. Google asks for at least four of them if there are any, so they wait for a real tablet.
