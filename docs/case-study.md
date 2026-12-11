# Case study: what goes wrong in apps like ours (11 December 2026)

The owner asked (11 Dec): study the apps like ours, find the real problems their users hit, and fix the same things in ours, so anyone can understand and read it easily. Sources are listed at the end; what users wrote is a small, loud sample, so this counts what comes up again and again, not exact numbers.

## The apps

Elgato Stream Deck and Stream Deck Mobile, Touch Portal, Deckboard, Macro Deck, the Razer Stream Controller with Loupedeck's software, and the OBS forum's beginners' threads.

## What their users struggle with, and where we stand

| # | The problem, as users tell it | Where we stand | What we do |
|---|---|---|---|
| 1 | **The phone can't find the PC.** Elgato's own help for Stream Deck Mobile lists the same causes every time: not on the same Wi-Fi, the firewall, and Windows calling the network "Public" | We said only "same Wi-Fi". Windows on a Public network, or a missed "Allow access" box, hides the PC from the phone with nothing on screen to say why | **Plan 6.47, done:** the pairing panel asks Windows (no administrator) whether this Wi-Fi is Public and, if so, says how to make it Private in one line; "Phone can't find this PC?" opens the four causes in the order to try them |
| 2 | **The phone keeps dropping off OBS** (Deckboard reviews) | The phone talks to our PC app, which keeps one link to OBS and tries again by itself; the phone shows a state only after OBS confirms it | Nothing new; keep it (rule: never guess) |
| 3 | **Setting it up is hard** ("incredibly intimidating", Loupedeck); keys are made only on the PC (Elgato's Stream Deck Mobile) | First run asks what you use and starts you with a ready deck; 26 starting and ready decks; Try your first key | Nothing new; more ready decks came in 6.40 |
| 4 | **Free is cut down** (Elgato's Stream Deck Mobile: six keys free), **accounts asked for** (Razer) | Free, every key, no account | Keep (CLAUDE.md: free first) |
| 5 | **Talking while muted, a muted mic in OBS, push-to-talk mix-ups** (OBS forum, the commonest beginners' fail) | Mic Guard, the check before going live, the mic in the dock | Nothing new; safety stays free |
| 6 | **Does OBS have to be set up by hand?** ("automatic detection of OBS would be nice", Deckboard) | Found by itself from OBS's own settings file | Keep |
| 7 | **The features people expect from Elgato's Stream Deck**: several steps on one key, folders, a deck per app that comes up by itself, your own pictures, shared decks | All there: steps, folders, Comes up by itself, a key's own picture, deck files | Keep |
| 8 | **Small words on keys** (a phone read at arm's length while live) | Small keys could shrink a name to 10 sp; the mini deck's state words were 11 px | **Plan 6.48, done:** never under 12 sp on a phone key (13 sp on larger keys), and 12 px on the mini deck; a longer name ends in "…" and TalkBack says it whole |

## What we learned to keep doing

- **Say why, in plain words, where it happens.** The commonest failure (1) was silent in every app we looked at. A warning on the screen where the person is stuck beats a help page.
- **Ready-made first, building later.** Templates and presets are what reviewers praise for first-time streamers.
- **Readable while live.** Bigger, bolder names over more words on a key.

## Sources

- Elgato, [Stream Deck Mobile: pairing and connection troubleshooting](https://help.elgato.com/hc/en-us/articles/360030677052-Elgato-Stream-Deck-Mobile-Pairing-and-Connection-Troubleshooting), [Pairing Stream Deck Mobile](https://help.elgato.com/hc/en-us/articles/360040314512-Elgato-Stream-Deck-Mobile-Pairing-Stream-Deck-Mobile), [Getting started with Stream Deck Mobile 2.0](https://help.elgato.com/hc/en-us/articles/16786832942221)
- [Stream Deck Mobile reviews](https://justuseapp.com/en/app/1440014184/elgato-stream-deck-mobile/reviews); Elgato, [How to be more productive with Stream Deck](https://www.elgato.com/explorer/products/stream-deck/how-to-be-more-productive-with-stream-deck/)
- [Deckboard on the App Store](https://apps.apple.com/app/id1586809191), [Deckboard reviews on the OBS forum](https://obsproject.com/forum/resources/deckboard.704/reviews), [Macro Deck on the OBS forum](https://obsproject.com/forum/threads/macro-deck.97343)
- [Windows Central: Razer Stream Controller review](https://www.windowscentral.com/accessories/razer-stream-controller-review), [GamesRadar+: Loupedeck Live review](https://gamesradar.com/loupedeck-live-review)
- OBS forum, [Muted mic](https://obsproject.com/forum/threads/muted-mic.10205/latest); [Ecamm: stream fails](https://ecamm.com/blog/stream-fails-the-mistakes-you-will-make-when-you-start-streaming/)
