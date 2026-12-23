# Version numbers and releases

How the apps are numbered and how a version reaches the download website (owner, 14 December 2026). The notes for each version are in [changelog.md](changelog.md).

## The rule: Semantic Versioning

Most software numbers its versions this way ([semver.org](https://semver.org)): three numbers, **MAJOR.MINOR.PATCH**.

- **PATCH** (1.0.0 → 1.0.1): only fixes. Nothing new to learn.
- **MINOR** (1.0.1 → 1.1.0): something new, and everything you had still works the same way.
- **MAJOR** (1.4.2 → 2.0.0): something you had works differently, like a deck file an older app can't open.

A version before it is ready for everyone gets a label after a dash, counted from 1:

- **1.0.0-alpha.N**: early, for the owner only.
- **1.0.0-beta.N**: complete, being tested by a few people. Fixes during testing are beta.2, beta.3 and so on.
- **1.0.0-rc.N**: a release candidate, the version that becomes 1.0.0 unless something is found.

Order: 1.0.0-alpha.3 < 1.0.0-beta.1 < 1.0.0-beta.2 < 1.0.0-rc.1 < 1.0.0 < 1.0.1. The PC app's update check and the Version check both follow it.

## Where we are

- Versions up to **0.76.0** were early test builds, numbered before this rule.
- The next release is **1.0.0-beta.1**. Fixes found while testing come out as 1.0.0-beta.2, beta.3.
- **1.0.0** is the day the apps are ready for everyone (production). After that, fixes are 1.0.1, new features 1.1.0.

## The beta channel

- **Settings › Beta versions** (under Check for updates) decides what the PC app offers: the newest version of all, or only the newest stable one. It is on by itself while the installed app is a test version, so a tester hears of the next beta.
- The website's `version.json` names both: `{"version": newest, "stable": newest stable}`. Stable means 1.0.0 or later with no dash, so until 1.0.0 there is none and betas go only to people with Beta versions on.
- The website labels a test version **Beta**, and once a stable version exists it links that version's release on GitHub beside the download.

## Rules that always hold

- **A number is never used twice.** Once a version is on the website, the next build has a new number, even if it only fixes a typo.
- **A change to the website alone keeps the version** (24 December 2026): the apps are the same, so no new number, no build and no update notice. A pull request to `main` that touches only `site/`, `docs/`, `tests/`, `scripts/`, `.github/` and `netlify.toml` passes the Version check as it is, the Builds workflow leaves the downloads alone, and Netlify serves the ones there are.
- **Every version has an entry** in [changelog.md](changelog.md), with its date. The Version check fails without one.
- **Every version has a tag and a release on GitHub**: tag `v1.0.0-beta.1`, release "KreZ Control 1.0.0-beta.1", with that version's notes and its downloads. Test versions (with a dash) are marked as pre-releases.
- **The phone's build number** (Android's versionCode) rises with every build by itself: it is the number of the GitHub build. Android refuses an update whose build number is not higher, so this keeps updates working.
- **The Windows file version** is the version as four numbers, because Windows' Properties can't show a label: alpha.N is X.Y.Z.N, beta.N is X.Y.Z.(100+N), rc.N is X.Y.Z.(200+N) and a release is X.Y.Z.1000. So 1.0.0-beta.2 is 1.0.0.102 and 1.0.0 is 1.0.0.1000, and Windows sorts them in the right order.

## How to release

1. During work, each pull request into `develop` adds its points under **Unreleased** in [changelog.md](changelog.md) (New, Improved, Fixed).
2. To release, run `node scripts/changelog.mjs next`. It suggests the next number: the next beta while testing; a minor raise when Unreleased has New points, otherwise a patch raise.
3. In one pull request from `develop` to `main`: set `VERSION` in `product.toml` to that number, and rename **Unreleased** to `<version> · <date>`, like `## 1.0.0-beta.1 · 15 December 2026`.
4. The Version check makes sure the number is higher than main's and has its changelog entry.
5. After the merge, GitHub builds the apps, updates the test-build release that the website downloads from, and creates the tag and the named release for the version, both with the version's notes. The website's What's new is rebuilt from the same changelog.

## Raising the number by itself

There is no label on pull requests that raises the number: the changelog already says what kind of change each point is, so `node scripts/changelog.mjs next` works the number out from it. That keeps one place to write things, instead of a label and a changelog point that can disagree.

## If GitHub refuses the tag

GitHub's build creates the tag itself. If that ever fails, or a tag has to be made by hand, the owner runs these in the project folder on their own computer (pushing a tag from the cloud was refused before):

```
git fetch origin main
git tag v1.0.0-beta.1 origin/main
git push origin v1.0.0-beta.1
```

Pushing a `v…` tag starts the build, which then creates the named release with its downloads.
