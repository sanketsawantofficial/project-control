// Walks the built website as an app, in a real Chrome (no packages: Node talks to it):
//
//   npm run build && node scripts/pwa-walk.mjs        CHROME=/path/to/chrome picks another
//
// It opens, installs and reopens the site, takes the server away to be truly offline, then
// puts a newer version up and checks nobody stays on the old one. The server below answers
// with netlify.toml's own headers. In a Chrome without an install command (a headless
// shell) the installing steps are skipped, and it says so.
import { cpSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { chrome, netlify, sleep, until } from "./browser.mjs";
import { fillIn, offlineCopy } from "./offline.mjs";

const site = fileURLToPath(new URL("../", import.meta.url));
const PORT = 4797;
const HOME = `http://localhost:${PORT}/`;
const NEWER = "99.0.0-walk";

// ---------- The site, and a newer version of it ----------

const scratch = mkdtempSync(join(tmpdir(), "pwa-walk-"));
const today = join(site, "dist");
const later = join(scratch, "later");
const version = JSON.parse(readFileSync(join(today, "version.json"), "utf8")).version;
cpSync(today, later, { recursive: true });
for (const name of readdirSync(later, { recursive: true })) {
  if (!/\.(html|json)$/.test(name)) continue;
  const text = readFileSync(join(later, name), "utf8");
  writeFileSync(join(later, name), text.replaceAll(version, NEWER));
}
writeFileSync(join(later, "sw.js"), fillIn(readFileSync(join(site, "public", "sw.js"), "utf8"), offlineCopy(later)));

// ---------- Netlify and Chrome (browser.mjs) ----------

let folder = today;
const { online, offline, stop } = netlify(PORT, () => folder);
const { send, attach, kill } = chrome(join(scratch, "profile"), HOME, ["--enable-devtools-pwa-handler", "--bypass-app-banner-engagement-checks"]);

// ---------- The walk ----------

let failed = 0;
function check(what, good, seen) {
  console.log(`${good ? "ok  " : "FAIL"} ${what}${good ? "" : `: ${JSON.stringify(seen)}`}`);
  if (!good) failed++;
}
const h1 = `document.querySelector("h1")?.textContent`;
const shown = `document.querySelector('meta[name="site-version"]')?.content`;
const NOT_SAVED = "This page isn't saved yet.";
const active = `navigator.serviceWorker.ready.then((r) => r.active?.state === "activated" && !!navigator.serviceWorker.controller)`;
const kept = `caches.open("x").then(() => caches.keys()).then(async (names) => { await caches.delete("x"); return names.filter((n) => n !== "x"); })`;

/** The pairing code read by a phone's own camera, and the docs search (hand test, 23 Dec). */
async function pairAndSearch(tab) {
  await tab.open("pair#v=2&h=192.168.1.20&p=8780");
  check("the pairing code's address opens its own page", (await tab.run(h1)) === "Scan this code inside the app", await tab.run(h1));
  await tab.open("docs/index.html");
  const type = (words) => tab.run(`(() => { const box = document.getElementById("docsSearch"); box.focus(); box.value = ${JSON.stringify(words)}; box.dispatchEvent(new Event("input")); })()`);
  const names = `[...document.querySelectorAll("#docsHits a b")].map((b) => b.textContent)`;
  for (const [words, page] of [["panic", "Panic and Undo"], ["sounds", "Sound board"], ["mic guard", "Mic Guard"]]) {
    await type(words);
    await until("the search's words", () => tab.run(`document.querySelectorAll("#docsHits span").length > 0`));
    const found = await tab.run(names);
    check(`searching "${words}" puts ${page} first`, found[0]?.toLowerCase() === page.toLowerCase(), found);
  }
  await tab.run(`document.getElementById("docsSearch").dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true }))`);
  await until("Enter to open it", () => tab.run(`/mic-guard/.test(location.pathname) && document.readyState === "complete"`));
  check("and Enter opens it", true);
  await type("zebra crossing");
  check("nothing found says so", /^Nothing matches/.test(await tab.run(`document.getElementById("docsFound").textContent`)));
  await type("");
  check("an empty box brings the list of pages back", await tab.run(`!document.getElementById("docsMenu").hidden && document.getElementById("docsHits").hidden`));
}

async function visitor(tab) {
  await tab.open("");
  await until("the offline copy", () => tab.run(active));
  const { errors, manifest } = await tab.send("Page.getAppManifest");
  check("Chrome reads the app's details with no error", errors.length === 0 && manifest?.name !== "", errors);
  const { installabilityErrors } = await tab.send("Page.getInstallabilityErrors");
  check("Chrome has nothing against installing it", installabilityErrors.length === 0, installabilityErrors);

  await tab.open("guide.html");
  await offline();
  await tab.open("");
  check("offline, the home page opens", (await tab.run(h1)) === "Your phone is now the control deck for your PC", await tab.run(h1));
  await until("the offline line", () => tab.run(`!!document.querySelector(".offline-line:not([hidden])")`));
  check("and says it's offline", true);
  await tab.open("guide.html");
  check("a page opened before still opens", (await tab.run(h1)) === "From download to your first tap", await tab.run(h1));
  await tab.open("docs/sounds.html");
  check("a page never opened says it isn't saved", (await tab.run(h1)) === NOT_SAVED, await tab.run(h1));
  await online();
  await tab.run(`window.dispatchEvent(new Event("online"))`);
  await until("the real page after reconnecting", () => tab.run(`!!${h1} && ${h1} !== ${JSON.stringify(NOT_SAVED)}`));
  check("and turns into the real page once back online", true);
}

/** Installs it as a person's Yes in Chrome's own box would; the app's window, or null. */
async function install(tab) {
  await tab.open("");
  const id = HOME;
  try {
    await send("PWA.getOsAppState", { manifestId: id });
  } catch (error) {
    // "Unknown manifest id" is Chrome's way of saying it isn't installed yet
    if (/wasn't found/.test(error.message)) return null;
  }
  await until("the Install button", () => tab.run(`!!document.querySelector(".install-site:not([hidden]) button:not([hidden])")`));
  check("the Install button shows in the footer", true);
  await tab.send("PWA.install", { manifestId: id });
  // Chrome's own box ticks "Open as window"; the command leaves the app in a tab until told
  await tab.send("PWA.changeAppUserSettings", { manifestId: id, displayMode: "standalone" });
  await send("PWA.launch", { manifestId: id });
  // The launch answers with the window; its page is the one that isn't our tab
  const page = await until("the app's page", async () => {
    const { targetInfos } = await send("Target.getTargets");
    return targetInfos.find((t) => t.type === "page" && t.targetId !== tab.targetId && t.url.startsWith(HOME));
  });
  const app = await attach(page.targetId);
  await until("the app to open", () => app.run(`document.readyState === "complete"`));
  const mode = await app.run(`["standalone", "minimal-ui", "fullscreen", "browser"].find((m) => matchMedia("(display-mode: " + m + ")").matches)`);
  check("it installs and opens in a window of its own", mode === "standalone", { mode, at: await app.run("location.href") });
  check("with no Install button there", !(await app.run(`!!document.querySelector(".install-site")`)));
  return app;
}

/** Offline with every page, asked for as the installed website asks (offline.js). */
async function wholeSite(app, installed) {
  if (!installed) await app.run(`navigator.serviceWorker.ready.then((r) => r.active.postMessage({ keep: "all" }))`);
  const { rest } = offlineCopy(today);
  await until("every page to be saved", () => app.run(`Promise.all(${JSON.stringify(rest)}.map((p) => caches.match(p))).then((all) => all.every(Boolean))`));
  await offline();
  const pages = rest.filter((path) => path.endsWith(".html"));
  const wrong = [];
  for (const path of pages) {
    await app.open(path);
    const title = await app.run(h1);
    if (!title || title === NOT_SAVED) wrong.push(path);
    const broken = await app.run(`Promise.all([...document.images].map((i) => { i.loading = "eager"; return i.decode().then(() => "", () => i.src); })).then((all) => all.filter(Boolean))`);
    wrong.push(...broken);
  }
  check(`installed, all ${pages.length} other pages open offline with their pictures`, wrong.length === 0, wrong);
  await app.open("docs/");
  check("so does an address without its file name", (await app.run(h1)) !== NOT_SAVED, await app.run(h1));
}

async function release(tab) {
  await tab.open("");
  check(`offline, the saved copy is ${version}`, (await tab.run(shown)) === version, await tab.run(shown));
  // The new version is out; the old page is still open when the connection comes back
  folder = later;
  await online();
  await tab.run(`window.dispatchEvent(new Event("online"))`);
  await until("the open page to become the new version", () => tab.run(`${shown} === ${JSON.stringify(NEWER)}`));
  check("a page left open becomes the new version by itself", true);
  const { build } = offlineCopy(later);
  await until("the new copy alone", async () => (await tab.run(kept)).join() === `site-${build}`);
  check("the new version's copy takes the old one's place", true);
  await offline();
  const old = [];
  for (const path of ["", "guide.html", "docs/sounds.html", "whats-new.html"]) {
    await tab.open(path);
    if ((await tab.run(shown)) !== NEWER) old.push(path);
    if ((await tab.run(h1)) === NOT_SAVED) old.push(`${path} is gone`);
    if (await tab.run(`[...document.querySelectorAll("a[download]")].some((a) => a.href.includes(${JSON.stringify(version)}))`)) old.push(`${path} has an old download`);
  }
  check("offline again, every page and download link is the new version's", old.length === 0, old);
}

try {
  await online();
  const { targetId } = await send("Target.createTarget", { url: "about:blank" });
  const tab = await attach(targetId);
  console.log((await send("Browser.getVersion")).product);
  await visitor(tab);
  await pairAndSearch(tab);
  const app = await install(tab);
  if (!app) console.log("skip installing: this Chrome has no install command");
  await wholeSite(app ?? tab, !!app);
  await release(app ?? tab);
} catch (error) {
  check(error.message, false);
} finally {
  kill();
  stop();
  await sleep(500);
  rmSync(scratch, { recursive: true, force: true, maxRetries: 5 });
}
console.log(failed ? `${failed} failed` : "The website works as an app");
process.exit(failed ? 1 : 0);
