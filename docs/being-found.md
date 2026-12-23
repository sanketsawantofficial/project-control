# Being found, and looking safe

A web search for "KreZ Control" found nothing of ours on 23 December 2026. These are the settings only the owner can change, with the words to paste. All free. About 15 minutes.

## GitHub settings

**Protect main** (5 minutes). Today anyone with write access, or one wrong command, can change what everyone downloads.

1. On the repository: **Settings › Rules › Rulesets › New ruleset › New branch ruleset**.
2. Name: `main`. Enforcement status: **Active**. Target branches: **Add target › Include default branch**.
3. Tick **Restrict deletions**, **Block force pushes** and **Require a pull request before merging**. Leave required approvals at 0, because you're the only one who can approve.
4. Tick **Require status checks to pass**, press **Add checks** and add these by name: `checks`, `libraries`, `version`, `Phone app`, `Website`, `PC app (Windows tests)`, `PC app (Windows build)`. All seven run on every release, because a release always changes `product.toml`.
5. Press **Create**.

**Private problem reports** (1 minute). [SECURITY.md](../SECURITY.md) sends people to a private form that is switched off today. Turn it on under **Settings › Advanced Security › Private vulnerability reporting › Enable**.

**About box** (2 minutes). On the repository's front page, press the gear beside **About**:

- **Description**

  ```
  Turn an Android phone into a control deck for your Windows PC. Works with OBS Studio, with Panic, a muted-mic warning and a check before you go live. Free, no account.
  ```

- **Website:** `https://krez-control.netlify.app`
- **Topics**

  ```
  obs-studio obs-websocket control-deck macro-pad streaming android windows remote-control soundboard productivity rust slint kotlin compose-multiplatform
  ```

**Picture for shared links** (1 minute). **Settings › General › Social preview**: upload [`site/public/img/share.jpg`](../site/public/img/share.jpg).

## A contact email

Choose one address for the app, not your personal inbox: everyone can see it. It's needed in five places:

1. The website's privacy policy and terms: `CONTACT_EMAIL` on Netlify ([website.md](website.md)). Until then they send people to GitHub.
2. Google Play: the developer email and the app's contact email.
3. The Microsoft Store: the support contact.
4. The feedback address of Google's closed test.
5. Replies to the tester invite.

## Google Search

The website now names every page for search engines (`sitemap.xml`, `robots.txt`), and each page says what a shared link shows. After the next release:

1. Open [Search Console](https://search.google.com/search-console), add `https://krez-control.netlify.app` as a **URL prefix**, and prove it's yours the way it offers.
2. Under **Sitemaps**, add `sitemap.xml`.

The proof is a file or a line on the website, so send Claude the name it asks for.

## The Compare page

`compare.html` sets KreZ Control beside Elgato Stream Deck Mobile, Touch Portal and Macro Deck. The facts and their sources are in `site/src/lib/rivals.ts`, read on the makers' own pages on 23 December 2026. Two rules keep it fair:

- Every line about another app comes from its maker's own page, and the page says when it was read.
- It says when another app is the better pick, and what ours can't do yet.

Read the sources again before each release; it's a line in the [release checklist](release-checklist.md).

## The demo video

One minute, no talking needed, words on screen. Film your real phone and real laptop. Don't show a stream key, a chat with names, or the pairing code.

**Before you film:** wipe the phone, set it to full brightness, turn on Do not disturb on both, and open OBS with a game or a video in it. Film the phone and the laptop's screen in one picture, from above and slightly to the side. Hold each shot two seconds longer than feels right.

| Time | Shot | Words on screen |
| --- | --- | --- |
| 0:00 to 0:05 | Close on the phone. A thumb presses **Gameplay**; OBS changes behind it | Your phone. Your PC's control deck. |
| 0:05 to 0:12 | You at the desk, talking. Mic muted in OBS. The phone turns red and buzzes | Talking while muted? It tells you first. |
| 0:12 to 0:16 | Press **Unmute**. The red goes | |
| 0:16 to 0:25 | A private message pops up on the laptop. Press **Panic**: break scene, camera gone, mic muted | Something private on screen? One key. |
| 0:25 to 0:29 | Press **Undo**. Everything is back | And one key back. |
| 0:29 to 0:36 | Press **Go live** with the replay buffer off. The check stops it; press **Start it**, then **Go live** | It checks before you go live. |
| 0:36 to 0:43 | A call on the laptop. Press **Mute** on the phone; the call's mic goes off | Not streaming? It mutes your call too. |
| 0:43 to 0:50 | On the PC, open **Edit deck** and change a key's name and colour. It changes on the phone | Change a key on the PC. |
| 0:50 to 0:55 | The old phone, turned over in your hand, then back on its stand | Works on Android 6 and newer. No account, no ads. |
| 0:55 to 1:00 | The logo on black | The website's address. Works with OBS Studio. |

The two safety shots come first because no price or key count shows them, and only the first 30 seconds play by themselves on Google Play. Put it on YouTube as **Unlisted** until you're happy with it, with ads off, because Google Play asks for that.

Two extra takes to film the same day:

- The phone's notification while live: open the app, start the stream, pull the notification down, press **Mute**, end the stream. Google asks for this clip ([stores/google-play.md](stores/google-play.md)).
- The whole first set-up without a cut, with a clock in the picture. It shows how long a beginner needs.
