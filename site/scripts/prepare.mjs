// Before Astro builds the pages: find this version's downloads on GitHub's "Latest test
// build" release, copy them next to the pages, and write what the pages show about them
// (src/data/build.json). Without a GITHUB_TOKEN the buttons link to GitHub instead.
// Netlify starts as soon as a change reaches main; GitHub needs a few minutes to make that
// change's files, so this waits for them, as the current site's builder does.
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import QRCode from "qrcode";
import { GROUPS, released } from "../../scripts/changelog.mjs";

const root = new URL("../", import.meta.url);
const home = readFileSync(new URL("../product.toml", root), "utf8");
const value = (name) => home.match(new RegExp(`^${name} = "([^"]+)"`, "m"))?.[1] ?? "";
const name = value("APP_NAME");
const version = value("VERSION");
const slug = name.replace(/[^A-Za-z0-9]+/g, "-").replace(/^-|-$/g, "");
const wanted = {
  setup: `${slug}-setup-${version}.exe`,
  apk: `${slug}-android-${version}.apk`,
};
const token = process.env.GITHUB_TOKEN ?? "";
const repo =
  process.env.GITHUB_REPOSITORY ||
  (process.env.REPOSITORY_URL ?? "").replace(/^.*github\.com[/:]/, "").replace(/\.git$/, "") ||
  "sanketsawantofficial/project-control";
const siteUrl = (process.env.URL ?? "").replace(/\/$/, "");
const api = "https://api.github.com";
const headers = { "User-Agent": "website-build", Accept: "application/vnd.github+json", ...(token ? { Authorization: `Bearer ${token}` } : {}) };

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

async function release() {
  const answer = await fetch(`${api}/repos/${repo}/releases/tags/test-build`, { headers });
  if (answer.status === 404) return null;
  if (!answer.ok) throw new Error(`GitHub said ${answer.status} for the release`);
  return answer.json();
}

async function waitForRelease() {
  const deadline = Date.now() + 600_000;
  let found = await release();
  // The files carry their version in their names. A change to the website alone has the
  // version that is out already, so it waits for nothing (docs/versions.md).
  while (!Object.values(wanted).every((file) => found?.assets?.some((asset) => asset.name === file))) {
    if (Date.now() > deadline) {
      throw new Error(found ? `The newest build has no files for ${version}. Did the last build finish?` : "GitHub has no published test build");
    }
    console.log("Waiting for GitHub to finish this change's downloads…");
    await sleep(20_000);
    found = await release();
  }
  return found;
}

async function download(asset) {
  // The file lives on another server after a redirect: that server never gets our token
  const first = await fetch(asset.url, { headers: { ...headers, Accept: "application/octet-stream" }, redirect: "manual" });
  const answer = first.status >= 300 && first.status < 400 ? await fetch(first.headers.get("location"), { headers: { "User-Agent": "website-build" } }) : first;
  if (!answer.ok) throw new Error(`Couldn't download ${asset.name}: ${answer.status}`);
  return Buffer.from(await answer.arrayBuffer());
}

// What's new, in users' words: docs/changelog.md, the same list each GitHub release is
// made from, so the site and the releases never differ. The home page shows the newest
// three versions; whats-new.html shows them all.
function versionsShown(list) {
  return list.map(({ version, shown, groups, note }) => ({
    version,
    date: shown,
    note,
    groups: GROUPS.filter((group) => groups[group]?.length).map((group) => ({ name: group, points: groups[group] })),
  }));
}

const files = {};
let published = "";
const everyVersion = versionsShown(released(readFileSync(new URL("../docs/changelog.md", root), "utf8")));
const changes = everyVersion.slice(0, 3);
// Known issues (plan 10.12): the points under "## Now" in docs/known-issues.md
const knownText = readFileSync(new URL("../docs/known-issues.md", root), "utf8");
const known = (knownText.split(/^## Now$/m)[1] ?? "").split("\n").filter((line) => line.startsWith("- ")).map((line) => line.slice(2).trim());
// The beta channel (plan 10.1): the newest stable version, 1.0.0 or later with no dash.
// Versions before 1.0.0 were test builds, so there is none until 1.0.0 is out.
const stable = everyVersion.map((v) => v.version).find((v) => v && !v.includes("-") && Number(v.split(".")[0]) >= 1) ?? null;
const beta = version.includes("-");
const stableUrl = beta && stable ? `https://github.com/${repo}/releases/tag/v${stable}` : "";
if (token) {
  const found = await waitForRelease();
  published = found.published_at ?? "";
  const assets = Object.fromEntries((found.assets ?? []).map((a) => [a.name, a]));
  mkdirSync(new URL("public/downloads/", root), { recursive: true });
  for (const [kind, file] of Object.entries(wanted)) {
    const asset = assets[file];
    if (!asset) throw new Error(`The release has no ${file}. Did the last build finish?`);
    const data = await download(asset);
    writeFileSync(new URL(`public/downloads/${file}`, root), data);
    // The SHA-256 of the very file served, so anyone can check their download
    const sha256 = createHash("sha256").update(data).digest("hex");
    files[kind] = { url: `downloads/${file}`, size: data.length, sha256 };
    console.log(`Fetched ${file} (${data.length} bytes)`);
  }
} else {
  for (const [kind, file] of Object.entries(wanted)) {
    files[kind] = { url: `https://github.com/${repo}/releases/download/test-build/${file}`, size: 0 };
  }
  console.log("No GITHUB_TOKEN: download buttons link to the GitHub release.");
}

// On a phone already? The QR code takes it straight to the Android app
const apkQr = siteUrl && files.apk.url.startsWith("downloads/")
  ? await QRCode.toString(`${siteUrl}/${files.apk.url}`, { type: "svg", errorCorrectionLevel: "M", margin: 2 })
  : "";

// Try it here on a phone (final design, "Website: try the deck"): the same demo, opened by a code
const tryQr = siteUrl
  ? await QRCode.toString(`${siteUrl}/index.html#try`, { type: "svg", errorCorrectionLevel: "M", margin: 2 })
  : "";

const build = { name, version, beta, stable, stableUrl, siteUrl, published, files, changes, known, apkQr, tryQr };
mkdirSync(new URL("src/data/", root), { recursive: true });
writeFileSync(new URL("src/data/build.json", root), JSON.stringify(build, null, 1) + "\n");
writeFileSync(new URL("src/data/changelog.json", root), JSON.stringify(everyVersion, null, 1) + "\n");
// What the PC app's update check reads (Settings › Check for updates): the newest version,
// the newest stable one for whoever doesn't want betas (plan 10.1), and the newest
// version's first three changes, which the PC passes to its phones' What's new card
// (final design). Nothing else.
const newestThree = (everyVersion[0]?.groups ?? []).flatMap((group) => group.points).slice(0, 3);
mkdirSync(new URL("public/", root), { recursive: true });
writeFileSync(new URL("public/version.json", root), JSON.stringify({ version, stable, changes: newestThree }) + "\n");
console.log(`Website data for ${name} ${version} written`);
