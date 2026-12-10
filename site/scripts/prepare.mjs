// Before Astro builds the pages: find this version's downloads on GitHub's "Latest test
// build" release, copy them next to the pages, and write what the pages show about them
// (src/data/build.json). Without a GITHUB_TOKEN the buttons link to GitHub instead.
// Netlify starts as soon as a change reaches main; GitHub needs a few minutes to make that
// change's files, so this waits for them, as the current site's builder does.
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import QRCode from "qrcode";
import { buildStudio } from "./studio.mjs";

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
const commit = process.env.COMMIT_REF ?? "";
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
  while (!found || (commit && found.target_commitish !== commit)) {
    if (Date.now() > deadline) {
      if (!found) throw new Error("GitHub has no published test build");
      console.log("The release for this change isn't ready; using the newest one there is.");
      return found;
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

// What's new, in users' words: the release notes at the top of docs/status.md
// ("0.66.0: **A new look.** More words…"). They live in the repo, so every build has them.
function releaseNotes(text, count = 4) {
  return [...text.matchAll(/^(\d+\.\d+\.\d+): \*\*(.+?)\*\*(.*)$/gm)].slice(0, count).map(([, version, title, rest]) => {
    const plain = rest.replace(/\*\*/g, "").replace(/\[([^\]]+)\]\([^)]+\)/g, "$1").replace(/`/g, "");
    // A bold heading is either a sentence of its own or the start of one: keep the words joined
    const first = plain.match(/^.*?[.!?](?=\s|$)/)?.[0] ?? plain;
    const short = first.length > 200 ? `${first.slice(0, 197).trimEnd()}…` : first;
    return { version, title, text: /^[\s:;,]/.test(short) ? short : ` ${short}` };
  });
}

const files = {};
let published = "";
const changes = releaseNotes(readFileSync(new URL("../docs/status.md", root), "utf8"));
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

// The owner's Studio: Netlify's OWNER_PASSPHRASE, or "mango" until one is set (owner, 21 November 2026)
const buildLine = `Version ${version}` + (published ? ` · ${published.slice(0, 10)}` : "");
const owner = buildStudio({
  root: new URL("../", root),
  site: root,
  passphrase: (process.env.OWNER_PASSPHRASE ?? "").trim() || "mango",
  appName: name,
  buildLine,
});

const build = { name, version, siteUrl, published, files, changes, apkQr, owner };
mkdirSync(new URL("src/data/", root), { recursive: true });
writeFileSync(new URL("src/data/build.json", root), JSON.stringify(build, null, 1) + "\n");
console.log(`Website data for ${name} ${version} written`);
