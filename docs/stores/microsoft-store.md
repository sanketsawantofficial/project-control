# The Microsoft Store: package, texts and answers

Everything for the PC app's store page, ready to copy. The rules were read on Microsoft's own pages on 23 December 2026: [Store policies 7.20](https://learn.microsoft.com/en-us/windows/apps/publish/store-policies), in force since 22 October 2026. Only the owner opens the account, answers for the app and presses Submit.

## Why

Today's Setup.exe has no signature, so Windows warns, and Smart App Control on Windows 11 can block it. Microsoft signs every store package itself, free. A paid certificate costs $150 to $300 a year and new files still warn at first ([Microsoft's page](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options)). Setup.exe stays on the website for people who prefer it.

## The owner's steps

1. Open an **Individual developer** account at `storedeveloper.microsoft.com`. Free. Needs a Microsoft account, a government ID and a selfie. Start there: other pages lead to an older, paid way in ([Microsoft's page](https://learn.microsoft.com/en-us/windows/apps/publish/whats-new-individual-developer)).
2. In Partner Center, reserve the name **KreZ Control**.
3. Open **Product management › View app identity details**. Copy **Package/Identity/Name** and **Package/Identity/Publisher** into `product.toml` as `STORE_IDENTITY` and `STORE_PUBLISHER`, or send them to Claude. They are public.
4. After the next release, download **for-microsoft-store** from that release's **Builds** run on GitHub (Actions › Builds). It holds one `.msix` file.
5. Upload it, paste the texts below, answer the questions and submit.

**Read this before step 1.** Microsoft says an individual account is for apps "not in relation to their business, trade, or profession", and an individual account can't become a company one later ([Microsoft's page](https://learn.microsoft.com/windows/apps/publish/partner-center/opening-a-developer-account)). A free app fits today. If a paid Pro version is certain, ask Microsoft which account to open before opening one.

## What the rules mean for this app

| The app | The rule | What we do |
| --- | --- | --- |
| Controls other programs and presses shortcuts | 10.1.1: describe the app and its limits truly. 10.6: ask only for rights it uses | The package asks for one right, `runFullTrust`, which every ordinary Windows program needs. The reason to give is below |
| Works with OBS Studio, which people install themselves | 10.2.4: name it at the beginning of the description | It is in the first lines. It isn't required: most keys work without it |
| Starts with Windows | 10.2.8: only with the person's yes, in Windows' own way | Off until switched on in Settings. The store copy uses Windows' own list (Settings › Apps › Startup) |
| Opens a port on the home network, for the phone | 10.2: never weaken the PC's security. 10.5.4: encrypt what you send | Private networks only. The link is encrypted and every message from a phone is signed. The package opens ports 8780 to 8789 and 5353, and no others |
| Looks for new versions on our website | Nothing bans it outside games, but the store updates its own apps | The store copy never looks and has no Download button. Settings says the store brings new versions |
| Is a Windows program with full rights | 10.5.1: a privacy policy, always | [Our policy](https://krez-control.netlify.app/privacy.html) |
| Can be removed cleanly | 10.2.7 | Windows removes the app and its settings together. Setup.exe keeps the settings; the store copy doesn't |

The store copy and the Setup.exe copy keep their settings apart. To move from one to the other: **Settings › Backups**, save, install the other one, restore. Only one of the two runs at a time.

## The package

`scripts/store-package.ps1` packs the same `deck-app.exe` that Setup.exe installs. `builds.yml` makes the package with every release and keeps it for 30 days. The version is turned into the store's form: 1.0.0-beta.11 is 1.0.111.0 ([versions.md](../versions.md)). Until `STORE_IDENTITY` is filled in, the package has a test identity that the store refuses.

**Not finished yet:** the package was being tried on a Windows computer on GitHub when the work paused on 23 December 2026 (install, open, Start with Windows, remove, and Microsoft's own certification kit). Finish that before the first upload.

## Texts to paste

**Name:** KreZ Control

**Short description**

```
Your Android phone becomes a deck of keys for your PC: mute the call, switch the scene, open an app, start a stream. Works with OBS Studio.
```

**Description**

```
Needs an Android phone (Android 6 or newer) with the free KreZ Control app, on the same Wi-Fi as this PC. The streaming keys need OBS Studio 30 or newer, which you install yourself. Most keys work without it.

KreZ Control turns the phone you already have into a control deck for your PC. Press a key on the phone and the PC does it.

FOR STREAMING
• Switch scenes, mute your mic, save a clip, start and stop. A key lights up only after OBS Studio says it worked.
• Panic: one key mutes your mic, hides your camera and cuts to your break scene. Undo puts back what was on.
• Mic Guard: start talking while your mic is muted, and your phone turns red and buzzes.
• The check before you go live looks at your mic, the scene on air and your recording space, and says what to fix.
• Twitch, YouTube and Kick chat in one list on the phone.

FOR WORK AND EVERYTHING ELSE
• Mute, camera and raise hand in Teams, Zoom, Google Meet and Discord.
• Open apps, files and websites, type a text you use often, move windows, control music and volume.
• Keys with several steps, and routines that run by themselves.
• Sounds from your own files. Philips Hue and Elgato lights.

PRIVATE BY DESIGN
• No account, no ads, no tracking.
• The phone talks to your PC over your own Wi-Fi, encrypted. Nothing passes through a server of ours, because there is none.
• Mic Guard reads how loud your mic is. Nothing is recorded.

Panic, Mic Guard and the check before you go live stay free, forever.

KreZ Control is still a test version. It works with OBS Studio and is not made by or affiliated with the OBS Project. Google Meet, Microsoft Teams, Zoom, Discord, Twitch, YouTube, Kick, Philips Hue and Elgato are trademarks of their owners.
```

**Product features** (one line each)

```
Your Android phone as a control deck
Scenes, mic, clips and streaming in OBS Studio
Panic hides everything with one key, and Undo brings it back
Mic Guard warns you when you talk while muted
A check before you go live
Mute, camera and raise hand in Teams, Zoom, Google Meet and Discord
Apps, files, websites, shortcuts, typing, music and volume
Keys with several steps, and routines
Your own sounds, and lights
No account, no ads, no tracking
```

**Search terms** (seven at most; the rules forbid other products' names)

```
control deck
macro keys
phone remote
streaming tools
shortcut keys
soundboard
mute button
```

**What's new:** the newest version's points from [changelog.md](../changelog.md).

**Category:** Utilities & tools. **Price:** free. **Website:** `https://krez-control.netlify.app`. **Privacy policy:** `https://krez-control.netlify.app/privacy.html`. **Support contact:** the owner's contact email.

**Copyright:** © 2026 Imarjja

## Why it needs full trust (Submission options)

```
KreZ Control is a desktop program that carries out what the user presses on their own phone: it sends keyboard shortcuts and media keys, opens programs, files and websites, changes the volume, controls windows, and connects to OBS Studio on the same PC through OBS's own WebSocket server. These need a full-trust desktop process. The phone connects over the local network with an encrypted link, and only phones the user paired are accepted. The app needs no administrator rights and installs no driver or service.
```

## Notes for certification

```
You can try the app without a phone and without OBS Studio.
1. Open it and choose Skip or go through the six set-up steps.
2. Home, Deck, Sounds, Routines and Settings all work on the PC alone. On the Deck page, press a key such as Calculator: the PC runs it.
3. To try it with a phone: install the Android app from https://krez-control.netlify.app, open Phones › Add a phone on the PC, and scan the code. Both must be on the same Wi-Fi, set as Private in Windows.
4. No account or password exists.
5. Start with Windows is off. It is turned on in Settings › Starting and updates, and uses the package's startup task.
```

## Age rating (the IARC questions): a draft

The owner answers these, because they are statements about the app.

| Question | Answer that fits the app today |
| --- | --- |
| Kind of app | Utility, productivity or communication: a utility |
| Violence, fear, sex, bad language, drugs, gambling | None. The Giveaway page draws a winner from a streamer's own chat; no money, no bets |
| Can people talk to each other or share content? | No. It shows the user's own public live chat, and sends nothing to it. If the form asks about showing content from other people, answer yes: chat is written by others and isn't filtered by us |
| Does it share the user's place? | No |
| Can people buy things? | No |
| Is it a web browser or a search engine? | No |

## Pictures

At least 1366 × 768, PNG. The files are in [pictures/microsoft](pictures/microsoft), 1920 wide, straight from the app with the stand-in person Riya.

| Order | File | Caption |
| --- | --- | --- |
| 1 | `1-edit.png` | Change a key, and it's on your phone a moment later |
| 2 | `2-check.png` | What to fix before you go live |
| 3 | `3-live.png` | While you're live: Panic, and what OBS Studio says about your stream |
| 4 | `4-routines.png` | Routines run steps by themselves |
| 5 | `5-pair.png` | Pair a phone by scanning a code |

Box art, 1:1: `box-1080.png` in the same folder.
