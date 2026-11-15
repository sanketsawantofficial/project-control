# Business plan

How the app makes money without making safety a paid feature. Prices and fees here are the plan; check each provider's current fees at signup, because they change. Not financial or legal advice.

## Prices

| Plan | Price | Notes |
| --- | --- | --- |
| Free | $0 forever | Everything that keeps a stream safe, 1 phone, 3 pages × 12 keys |
| Pro yearly | $12 a year (₹499 in India) | All Pro features, up to 3 devices |
| Pro lifetime | $29 once (₹1,199 in India) | Same as yearly, paid once |
| Founders lifetime | $19 (₹799) | First 500 buyers only |

- No monthly plan: at $1.99 a month the fixed payment fee eats about 30%.
- Free vs Pro split: [product.md](product.md#free-first). Paid plans arrive in stage 6, after the free beta.

## Payments

A merchant of record (MoR) sells on our behalf and handles VAT and GST worldwide.

| Option | Why it's on the list |
| --- | --- |
| Dodo Payments | Shortlisted; strong for India-based sellers |
| Paddle | Shortlisted; long track record |
| Creem | Cheapest seen: 3.9% + $0.40 |
| Polar | Developer-focused alternative |
| Lemon Squeezy | Now owned by Stripe; watch for changes |

Planning figure: 5% + $0.50 a sale, so we keep about 86–93% (about 91% of $12, 93% of $29, 86% of ₹499).

## Licences and login (stage 6)

- Sign in with a magic link by email (Resend or Brevo); no passwords to store.
- The app checks the licence weekly and keeps a signed token that works offline for 30 days.
- Free users never need an account.

## Running costs

| Item | Cost |
| --- | --- |
| Licence server: Cloudflare Workers + D1 | $0 on the free tier; about $0–5 a month up to 100,000 Pro users |
| Website and docs: Cloudflare Pages or GitHub Pages | $0 |
| Windows app: Microsoft Store | $0 for individual developers; the Store signs, hosts and updates the MSIX |
| Android helper app: Google Play | $25 once; new accounts need a closed test with 12 testers for 14 days |
| Starter sound pack: paid ElevenLabs plan, or CC0 sounds | One month of a paid plan, or $0 |
| Domain and trademark (India, classes 9 and 42) | Domain yearly; ₹4,500 per class |

Year one cash: about $170 in total.

## Distribution

1. Testing: a zip from GitHub Releases on this private repo, shared with testers.
2. Launch: Microsoft Store (free, signed, auto-updates); Google Play for the Android helper app; a simple website with clear docs.
3. Google's Android developer verification starts in four countries from 30 September 2026 and goes global in 2027, so verify the developer account early.
