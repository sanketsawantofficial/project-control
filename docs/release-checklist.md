# Release checklist

The same steps for every release (plan 10.6). Versions and how they are numbered: [versions.md](versions.md). GitHub checks the steps marked **auto** by itself; the rest are ticked by whoever makes the release.

## Before the pull request to main

1. Everything for this release is merged into `develop`, and Now in [plan.md](plan.md) says what's in it.
2. On `develop`: `npm run check` passes (the repo's tests, the PC app's `cargo fmt`, `clippy` and tests, the website).
3. The clean-PC and clean-phone walk ran on this code and passed: push it to a `test/<name>` branch, which starts `walk.yml` (Actions › Walk).
4. Every change a person would notice has a point under Unreleased in [changelog.md](changelog.md), in plain words. Read them once as a tester would.
5. The Compare page is still true: read every source in `site/src/lib/rivals.ts` again, fix what changed and set `CHECKED` to that day.
6. Pictures are current: `npm run pc-shots` and `npm run phone-shots` show no changed screen left out.
7. `node scripts/changelog.mjs next` gives the version. Set it as `VERSION` in `product.toml` and rename Unreleased to `<version> · <date>`.
8. [status.md](status.md) says what's in this version and what's left, and the known issues are listed (plan 10.12).

## The pull request to main

9. **auto** Version check: the version is higher than main's and has its changelog entry.
10. **auto** Checks: the repo's tests, licences and known security holes in every library, the stand-in OBS against real OBS.
11. **auto** Apps: the PC app built and tested on Windows, the phone app built and tested, the website built.
12. Merge only when all three are green.

## After the merge

13. **auto** Builds, all signed with our own Android key once it exists: the downloads, "Latest test build", the tag `v<version>` and the named release with its notes. If the tag is refused, the owner pushes it by hand ([versions.md](versions.md)).
14. The website shows the new version in its footer and in What's new (it rebuilds after the release).
15. Download Setup.exe and the APK from the website, install over the last version on the owner's laptop and phone, pair, press a key and Panic.
16. The run's **for-microsoft-store** and **for-google-play** files: the owner uploads them when the stores are open ([stores/microsoft-store.md](stores/microsoft-store.md), [stores/google-play.md](stores/google-play.md)). They stay on GitHub for 30 days.
17. Tell the beta testers, with the What's new link and the feedback form (plan 10.16, 10.5).
