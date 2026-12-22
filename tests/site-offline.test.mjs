// The website's offline copy (site/public/sw.js, filled in by site/scripts/offline.mjs):
// what it holds, that any change to the site starts a fresh one, and that a connection
// always wins over it. site/scripts/pwa-walk.mjs walks the built site in a real Chrome.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import vm from "node:vm";
import { fillIn, offlineCopy } from "../site/scripts/offline.mjs";
import { read } from "./lib.mjs";

const WORKER = read("site", "public", "sw.js");
const FILES = [
  "index.html", "lite.html", "offline.html", "404.html", "guide.html", "docs/index.html", "site.css", "design.css", "home.css", "lite.css", "slow.js",
  "home-data.js", "home.js", "site.js", "theme.js", "offline.js", "logo.svg", "icon-192.png", "manifest.webmanifest", "fonts/a.woff2", "fonts/OFL.txt", "img/home/pc.webp", "img/deck.jpg", "sw.js", "version.json",
  "downloads/app-setup-1.0.0.exe", ".well-known/security.txt",
];

function built(change = {}) {
  const folder = mkdtempSync(join(tmpdir(), "site-"));
  for (const name of FILES) {
    mkdirSync(dirname(join(folder, name)), { recursive: true });
    writeFileSync(join(folder, name), change[name] ?? name);
  }
  const copy = offlineCopy(folder);
  rmSync(folder, { recursive: true });
  return copy;
}

/** The worker with a pretend server and pretend storage. */
function worker(copy, stores = new Map()) {
  const heard = {};
  const net = { up: true, status: {}, asked: [] };
  const where = (request) => (typeof request === "string" ? request : request.url).replace("https://site.test", "");
  const open = (name) => {
    if (!stores.has(name)) stores.set(name, new Map());
    const held = stores.get(name);
    return { match: async (r) => held.get(where(r)), put: async (r, answer) => void held.set(where(r), answer) };
  };
  const fetch = async (request) => {
    const path = where(request);
    net.asked.push(path);
    if (!net.up) throw new TypeError("Failed to fetch");
    return new Response(`new ${path}`, { status: net.status[path] ?? 200 });
  };
  class Request {
    constructor(url, options) { Object.assign(this, { url }, options); }
  }
  const self = {
    location: { origin: "https://site.test" },
    addEventListener: (name, act) => { heard[name] = act; },
    skipWaiting: async () => {},
    clients: { claim: async () => {} },
  };
  const caches = {
    open: async (name) => open(name),
    keys: async () => [...stores.keys()],
    delete: async (name) => stores.delete(name),
    match: async (r) => [...stores.values()].map((held) => held.get(where(r))).find(Boolean),
  };
  vm.runInNewContext(fillIn(WORKER, copy), { self, caches, fetch, Request, Response, URL, Promise, Error });
  const happen = async (name, event = {}) => {
    const waits = [];
    let answer;
    heard[name]({ ...event, waitUntil: (p) => waits.push(p), respondWith: (p) => { answer = p; } });
    const got = await answer;
    await Promise.all(waits);
    return got;
  };
  const get = (path, mode = "navigate") => happen("fetch", { request: { url: `https://site.test${path}`, method: "GET", mode } });
  return { net, stores, happen, get };
}

test("the copy holds the site, and never the downloads or the version check", () => {
  const { first, rest } = built();
  assert.ok(first.includes("/index.html") && first.includes("/offline.html") && first.includes("/fonts/a.woff2") && first.includes("/img/home/pc.webp"));
  assert.deepEqual(rest, ["/docs/index.html", "/guide.html", "/img/deck.jpg"]);
});

test("any change to a built file starts a fresh copy; the same site keeps its number", () => {
  assert.equal(built().build, built().build);
  assert.notEqual(built().build, built({ "guide.html": "a new link" }).build);
  assert.notEqual(built().build, built({ "version.json": "2" }).build);
});

test("a new version removes the old copy", async () => {
  const site = worker(built(), new Map([["krez-site-v1", new Map()], ["site-old", new Map()]]));
  await site.happen("install");
  await site.happen("activate");
  assert.deepEqual([...site.stores.keys()], [`site-${built().build}`]);
});

test("with a connection the server's page wins, even over a saved one", async () => {
  const site = worker(built());
  await site.happen("install");
  site.stores.get(`site-${built().build}`).set("/index.html", new Response("old"));
  assert.equal(await (await site.get("/")).text(), "new /");
});

test("offline: the saved page at each of its addresses, else the page that says so", async () => {
  const site = worker(built());
  await site.happen("install");
  await site.get("/guide.html");
  site.net.up = false;
  const text = async (path) => (await site.get(path)).clone().text();
  assert.equal(await text("/"), "new /index.html");
  assert.equal(await text("/guide"), "new /guide.html");
  assert.equal(await text("/docs/"), "new /offline.html");
  assert.equal((await site.get("/img/deck.jpg", "no-cors")).type, "error", "a picture never turns into a page");
});

test("the downloads and the version check never go through the copy", async () => {
  const site = worker(built());
  assert.equal(await site.get("/version.json", "cors"), undefined);
  assert.equal(await site.get("/downloads/app-setup-1.0.0.exe"), undefined);
});

test("an installed website keeps every page, and gets the next version whole or not at all", async () => {
  const site = worker(built());
  await site.happen("install");
  await site.happen("message", { data: { keep: "all" }, source: { postMessage: () => {} } });
  site.net.up = false;
  assert.equal(await (await site.get("/docs/")).text(), "new /docs/index.html");

  const next = worker(built({ "guide.html": "2" }), site.stores);
  next.net.status["/img/deck.jpg"] = 500; // the connection fails half-way
  await assert.rejects(next.happen("install"));
  next.net.status = {};
  await next.happen("install");
  await next.happen("activate");
  next.net.up = false;
  assert.equal(await (await next.get("/guide.html")).text(), "new /guide.html");
  assert.equal(site.stores.size, 1);
});
