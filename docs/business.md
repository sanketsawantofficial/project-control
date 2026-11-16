# Business plan

How the app makes money without making safety a paid feature. Prices and fees here are the plan; check each provider's current fees at signup, because they change. Facts last checked in November 2026. Not financial or legal advice.

## Prices

| Plan | Price | Notes |
| --- | --- | --- |
| Free | $0 forever | Everything that keeps a stream safe, 1 phone, 3 pages × 12 keys |
| Pro yearly | $12 a year (₹499 in India) | All Pro features, up to 3 phones at once |
| Pro lifetime | $29 once (₹1,199 in India) | Every Pro feature for as long as the app exists |
| Founders lifetime | $19 (₹799) | First 500 buyers only; show the real number left |

- No monthly plan: at $1.99 a month the fixed payment fee eats about 30%.
- The price shown is the price paid, tax included. Buyers in India and Europe expect that, and for consumer prices in the EU it's the law.
- Free vs Pro split: [product.md](product.md#free-first). Paid plans arrive in stage 6, after the free beta.
- Open question: sell pay-once only at launch and drop the yearly plan? See [decisions.md](decisions.md).

## What each sale keeps

Planning figure: 5% + $0.50 a sale, with ₹94 to the dollar.

| Sale | Before tax | If the price includes tax |
| --- | --- | --- |
| $29 lifetime | About $27 (93%) | About $22 in Europe (77%) |
| $12 yearly | About $10.90 (91%) | About $8.90 in Europe (74%) |
| ₹1,199 lifetime | About ₹1,090 (91%) | About ₹910 (76%) |
| ₹499 yearly | About ₹427 (86%) | About ₹350 (70%) |

A provider with a low fixed fee matters most in India: at 4% + $0.15 for UPI, a ₹499 sale keeps about ₹390 after tax (78%) instead of ₹350.

## Payments

A merchant of record (MoR) sells on our behalf and handles VAT and GST worldwide. Pick one that does all of these: pays out to an Indian bank, takes UPI, shows prices with tax included, gives 14-day refunds, and can hand out licence keys.

| Option | Fee when last checked | Notes |
| --- | --- | --- |
| Dodo Payments | 4% + $0.40; 4% + $0.15 for Indian cards and UPI | Built for sellers in India; takes UPI; licence keys built in. Shortlisted |
| Paddle | 5% + $0.50 | Long track record; pays out monthly; no licence keys of its own. Shortlisted |
| Polar | 4–5% + $0.40–0.50; its rates changed in 2026 | Licence keys built in; check that it pays out to India |
| Creem | About 3.9% + $0.40 | Younger company; check UPI and payouts to India |
| Lemon Squeezy | 5% + $0.50 | Being folded into Stripe's own product; don't start here |

Apply during stage 5: approval takes days to weeks, and one provider may say no.

## Licences, with no login (stage 6)

- The buyer gets a licence key by email from the payment provider and pastes it into the laptop app once. No account, no password, no login emails.
- The provider holds the buyer's email. We hold no personal data at all.
- Pro keeps working offline for at least 30 days, so it never stops mid-stream.
- "Up to 3 phones at once" is counted by the laptop app itself.
- Free users never need a key or the internet.
- Open question: use the provider's keys, or keys we sign ourselves that work offline forever? See [decisions.md](decisions.md).

## Selling rules

- Pro is sold on the website and in the laptop app. The Android app sells nothing and links to no payment page: Google Play charges a service fee on sales made or linked from an app and has strict rules about it.
- No offers while the streamer is live. No countdown timers, no "limited time" unless it is literally true.

## Running costs

| Item | Cost |
| --- | --- |
| Licence checks: the payment provider's own keys, or a tiny signing service on Cloudflare's free tier | $0 |
| Website and docs: Cloudflare Pages or GitHub Pages | $0 |
| Windows app: Microsoft Store | $0 for individual developers; the Store signs, hosts and updates the MSIX |
| Android app: Google Play | $25 once; new accounts need a closed test with 12 testers for 14 days |
| Starter sound pack: paid ElevenLabs plan, or CC0 sounds | One month of a paid plan, or $0 |
| Domain and trademark (India, classes 9 and 42) | Domain yearly; ₹4,500 per class |

Year one cash: about $140–170 in total, plus a lawyer's view on the name if we need one.

## Distribution

1. Testers, from stage 3: a private Microsoft Store link (signed, so Windows shows no warning) and the Google Play closed test. Never an unsigned download.
2. Launch: public Microsoft Store and Google Play listings, and a simple website where visitors can try the deck in their browser.
3. Store listings say "needs OBS Studio" and "needs the free Windows app" in their first lines.
4. Google's Android developer verification began rolling out on 30 September 2026 in Brazil, Indonesia, Singapore and Thailand and goes global in 2027, so verify the developer account when creating it.

## Numbers to watch, without tracking anyone

| Number | Target | Where it comes from |
| --- | --- | --- |
| New people who finish setup | 8 of 10 | Watching beta testers |
| Still using it in week 3 | Half of beta streamers | Asking them |
| Crashes | No new crash group per release | Store and Play health reports |
| Free users who buy Pro | 3–5% | Provider's sales ÷ store installs |
| Refunds | Under 3% of sales | Provider's dashboard |
