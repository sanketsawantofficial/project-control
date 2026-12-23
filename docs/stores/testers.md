# Inviting testers

Nobody outside this project is known to use the app yet. The first testers find what we can't. Only the owner sends these. The page testers read is [Test it for 14 days](../../site/src/docs/testing.md), on the website after the next release.

## When

After the first release signed with your own key ([release-key.md](../release-key.md)), and after you've streamed with it yourself for 3 hours. Not before: anyone who installs today's app has to uninstall it later.

## Who

- First 3 to 5 people you know, who stream on a Windows PC with OBS Studio and have an Android phone to spare. Watch one of them set it up, and say nothing while you watch.
- Then up to about 20, so that 12 stay for Google Play's 14 days in a row.
- A mix helps: someone new to streaming, someone with a very old phone, someone who uses another deck app today.

## The message

Send it yourself, one person at a time. Say how you know them in the first line.

```
Hi! I'm building KreZ Control, a free app that turns an Android phone into a control deck for a Windows PC. It switches OBS scenes, mutes your mic, and warns you when you talk while muted. Would you test it for 14 days, 5 to 10 minutes a day, and on 3 of your normal streams? It's still a test version, so things can go wrong, and I want to hear about each one. No account, no ads, no payment. If yes, tell me your phone model and I'll send the link.
```

When they say yes:

```
Thank you! Start here: https://krez-control.netlify.app/docs/testing.html
Windows will warn you when you install, because the app isn't signed yet: choose More info, then Run anyway. If there's no Run anyway, stop and tell me. If something goes wrong, send me three lines: what you did, what happened, what you expected.
```

When Google Play's closed test is open:

```
The Android app is now on Google Play for testers. Send me the email address of your Google account and I'll add you, then send the link to join. Please stay in the test for 14 days in a row, even on days you don't open it, because Google counts the days.
```

## What to write down

One line for each tester. Google asks for a summary of this when you apply for the public release.

| Tester | Phone, Android | Day 1: minutes to the first key | Live days done (of 3) | Lost connections | Problems sent | Still using it on day 21 |
| --- | --- | --- | --- | --- | --- | --- |
| | | | | | | |

**It goes well when:** 8 of 10 get their first key within 3 minutes, nobody's stream is disturbed, and half still use it in week three. Those targets come from [production.md](../production.md) and [roadmap.md](../roadmap.md).

Leave testers' names and email addresses out of this repository, because everyone can read it.
