// The deck in a web browser (plan 9.19): runs the real page's script against the real PC
// link (pc/link/examples/stand_in_pc.rs) with a small stand-in for the browser's page:
// the page and its headers, pairing with the address's ticket, drawing the deck, a press,
// Panic, signing in again with what it kept, and a used address keeping that pairing.
// Run by the Phone app job on GitHub, after the stand-in PC is built:
//
//     NODE_TLS_REJECT_UNAUTHORIZED=0 node tests/web-deck.mjs pc/link/src/web_deck.html pc/target/debug/examples/stand_in_pc
//
// (The PC's certificate is its own, so the check skips the browser's certificate warning.)
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import https from "node:https";
import vm from "node:vm";
import { createInterface } from "node:readline";

const html = readFileSync(process.argv[2], "utf8");
const exe = process.argv[3];
let script = html.split("<script>")[1].split("</script>")[0].replace("/*ICONS*/", '{"scene":"<svg viewBox=\'0 0 24 24\'></svg>"}');
script = script.replace("hear(message).catch(() => {});", "hear(message).catch((e) => { errors.push(String(e && e.stack || e)); });");

const pc = spawn(exe, [], { stdio: ["pipe", "pipe", "inherit"] });
const first = JSON.parse(await new Promise((r) => createInterface({ input: pc.stdout }).once("line", r)));
const url = new URL(first.web);
const fails = [];
const check = (ok, what) => { if (!ok) fails.push(what); console.log((ok ? "ok   " : "FAIL ") + what); };

// 1. The page itself, and its headers
const res = await new Promise((r, j) => https.get({ host: "127.0.0.1", port: first.port, path: "/", rejectUnauthorized: false }, (res) => {
  let body = ""; res.on("data", (d) => body += d); res.on("end", () => r({ status: res.statusCode, headers: res.headers, body }));
}).on("error", j));
check(res.status === 200 && res.body.includes("<script>"), "GET / gives the page");
check(/frame-ancestors 'none'/.test(res.headers["content-security-policy"] || ""), "page has a strict CSP");
const miss = await new Promise((r) => https.get({ host: "127.0.0.1", port: first.port, path: "/x", rejectUnauthorized: false }, (res) => r(res.statusCode)));
check(miss === 404, "other paths are 404");

// 2. A fake DOM
const all = [];
class El {
  constructor(tag) { this.tagName = tag; this.children = []; this.listeners = {}; this.style = { setProperty: (k, v) => { this.style[k] = v; } };
    this.dataset = {}; this.attrs = {}; this.className = ""; this.textContent = ""; this.value = ""; all.push(this);
    const self = this; this.classList = { set: new Set(), add(...c) { c.forEach((x) => this.set.add(x)); }, remove(...c) { c.forEach((x) => this.set.delete(x)); },
      toggle(c, on) { if (on === undefined) on = !this.set.has(c); on ? this.set.add(c) : this.set.delete(c); return on; }, contains(c) { return this.set.has(c) || self.className.split(" ").includes(c); } }; }
  append(...k) { for (const c of k) { if (typeof c === "object") { c.parent = this; this.children.push(c); } } }
  appendChild(c) { this.append(c); return c; }
  replaceChildren(...k) { this.children = []; this.append(...k); }
  setAttribute(k, v) { this.attrs[k] = String(v); }
  getAttribute(k) { return this.attrs[k]; }
  removeAttribute(k) { delete this.attrs[k]; }
  addEventListener(t, f) { (this.listeners[t] ||= []).push(f); }
  removeEventListener() {}
  fire(t, extra = {}) { const ev = { type: t, preventDefault() {}, stopPropagation() {}, button: 0, pointerId: 1, target: this, ...extra };
    for (const f of this.listeners[t] || []) f(ev); if (this["on" + t]) this["on" + t](ev); }
  setPointerCapture() {} releasePointerCapture() {} focus() {} blur() {}
  get options() { return this.children; }
  querySelector(sel) { return findIn(this.children, sel.trim()); }
  querySelectorAll() { return []; }
  get parentElement() { return this.parent || null; }
  get isConnected() { let e = this; while (e.parent) e = e.parent; return e.root === true; }
  text() { return [this.textContent, ...this.children.map((c) => c.text())].join(" ").replace(/\s+/g, " ").trim(); }
}
function flat(list) { return list.flatMap((c) => [c, ...flat(c.children)]); }
function matches(el, part) {
  const m = part.match(/^\[data-key="(.*)"\]$/); if (m) return el.dataset.key === m[1];
  if (part.startsWith(".")) return el.className.split(" ").includes(part.slice(1)) || el.classList.set.has(part.slice(1));
  return el.tagName === part;
}
function findIn(list, sel) {
  const parts = sel.split(" ");
  let found = flat(list).filter((e) => matches(e, parts[0]));
  for (const p of parts.slice(1)) found = found.flatMap((e) => flat(e.children).filter((c) => matches(c, p)));
  return found[0] || null;
}
const ids = {};
const body = new El("body"); body.root = true;
for (const id of ["awakeNote", "back", "bar", "deviceLine", "dot", "forget", "gear", "grid", "homescreen", "main", "message", "mic", "pages", "panic", "profiles", "sheet", "sheetDone", "thisDevice", "tipDone", "title", "toast", "undo"]) { ids[id] = new El(id === "profiles" ? "select" : "div"); ids[id].id = id; body.append(ids[id]); }
const docEl = new El("html");
const document = { getElementById: (id) => ids[id] || null, createElement: (t) => new El(t), createElementNS: (_, t) => new El(t),
  querySelector: (sel) => findIn([body], sel), querySelectorAll: (sel) => flat([body]).filter((e) => matches(e, sel)), documentElement: docEl, title: "", body, addEventListener() {}, hidden: false };
const store = new Map();
const localStorage = { getItem: (k) => store.has(k) ? store.get(k) : null, setItem: (k, v) => store.set(k, String(v)), removeItem: (k) => store.delete(k) };
const errors = [];
const sent = [];
class LoggedSocket extends WebSocket { send(d) { sent.push(JSON.parse(d)); super.send(d); } }
const location = { hash: url.hash, host: url.host, pathname: "/", protocol: "https:" };
const ctx = { document, localStorage, location, history: { replaceState: () => { location.hash = ""; } }, navigator: { userAgent: "Mozilla/5.0 (iPad; CPU OS 17_0 like Mac OS X)", maxTouchPoints: 5 },
  WebSocket: LoggedSocket, crypto: globalThis.crypto, TextEncoder, URLSearchParams, setTimeout, clearTimeout, setInterval, clearInterval, btoa, atob, console, errors,
  CSS: { escape: (s) => String(s).replace(/"/g, '\\"') }, requestAnimationFrame: (f) => setTimeout(() => f(Date.now()), 16), cancelAnimationFrame: clearTimeout,
  URL, Blob, Image: class { }, matchMedia: () => ({ matches: false, addEventListener() {} }), performance, addEventListener() {}, removeEventListener() {} };
ctx.window = ctx;
vm.createContext(ctx);
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
try { vm.runInContext(script, ctx, { filename: "web_deck.js" }); } catch (e) { errors.push(String(e.stack)); }
for (let i = 0; i < 50 && !findIn([body], '[data-key="k1"]'); i++) await wait(100);
check(location.hash === "", "ticket taken out of the address bar");
check(sent.some((m) => m.type === "pair" && m.name === "Browser on iPad"), "pairs with the ticket as Browser on iPad");
check(!!JSON.parse(store.get("deck-browser") || "null")?.secret, "keeps the secret for next time");
check(!ids.homescreen.classList.contains("hidden"), "an iPad in Safari is shown how to keep it on the home screen");
ids.tipDone.onclick();
check(ids.homescreen.classList.contains("hidden") && store.get("deck-browser-home") === "seen", "Got it puts the tip away for good");
check(ids.dot.classList.contains("on"), "dot shows connected");
const key = findIn([body], '[data-key="k1"]');
check(!!key && key.text().includes("Gameplay"), "draws the Gameplay key");
check(document.title.length > 0, "title set: " + document.title);
// press the key: pointer down then up
if (key) { key.fire("pointerdown"); key.fire("pointerup"); key.fire("click"); }
for (let i = 0; i < 30 && !sent.some((m) => m.type === "press"); i++) await wait(100);
await wait(500);
const presses = sent.filter((m) => m.type === "press");
check(presses.length === 1 && presses[0].key === "k1" && presses[0].deck === "d1", "one press of k1 on its deck sent: " + JSON.stringify(presses));
check(ids.toast.textContent.includes("Pressed k1"), "toast shows the PC's answer: " + ids.toast.textContent);
// A held key: news that comes meanwhile never draws the deck again under the finger, or
// its letting go is lost and the key stays held on the PC
const talk = findIn([body], '[data-key="k2"]');
const holds = () => sent.filter((m) => m.key === "k2").map((m) => m.ptt).join(" ");
talk.fire("pointerdown");
vm.runInContext("draw()", ctx);
check(findIn([body], '[data-key="k2"]') === talk && holds() === "down", "a held key stays under the finger: " + holds());
talk.fire("pointerup"); talk.fire("pointerleave");
check(holds() === "down up", "letting go is sent once: " + holds());
check(findIn([body], '[data-key="k2"]') !== talk, "the news that waited is drawn then");
const typed = findIn([body], '[data-key="k2"]');
typed.fire("keydown", { key: " " }); typed.fire("keydown", { key: " " }); typed.fire("keyup", { key: " " });
check(holds() === "down up down up", "Space holds it from a keyboard: " + holds());
// A key with a live number: the PC is asked for it, and it's read out with the key's name
const number = () => findIn([body], '[data-key="k3"] .number')?.textContent;
for (let i = 0; i < 30 && number() !== "37%"; i++) await wait(100);
check(number() === "37%", "a number key shows the PC's number: " + number());
check(findIn([body], '[data-key="k3"]')?.attrs["aria-label"] === "Processor, 37%", "a screen reader hears its name and number");
await wait(2300);
check(sent.filter((m) => m.type === "numbers").length >= 2, "and is asked for again while it's on screen");
document.hidden = true;
const askedSoFar = sent.filter((m) => m.type === "numbers").length;
await wait(2300);
check(sent.filter((m) => m.type === "numbers").length === askedSoFar, "not while the page is out of view");
document.hidden = false;
// The mic's key says what the PC says the mic is, in words and to a screen reader
vm.runInContext('deck.pages[0].keys.push({ id: "k4", label: "Mic", icon: "mic", kind: "mute.toggle", source: "Mic/Aux" }); state = { obs: "connected", mic: "muted", micName: "Mic/Aux" }; draw()', ctx);
check(findIn([body], '[data-key="k4"]')?.attrs["aria-label"] === "Mic, Muted", "a muted mic's key says Muted");
// Panic
ids.panic.fire("click");
await wait(500);
check(sent.some((m) => m.type === "panic"), "panic sent");
// The mic and Undo, as in the phone app's bar
ids.mic.fire("click"); ids.undo.fire("click");
await wait(200);
check(sent.some((m) => m.type === "mic") && sent.some((m) => m.type === "undo"), "the mic and undo sent");

// 3. Sign in again with what it kept (a second page load)
const kept = store.get("deck-browser");
sent.length = 0; for (const k of Object.keys(ids)) ids[k].replaceChildren();
location.hash = "";
const ctx2 = { ...ctx, location: { ...location, hash: "" }, document };
ctx2.window = ctx2; vm.createContext(ctx2);
store.set("deck-browser", kept);
vm.runInContext(script, ctx2, { filename: "web_deck2.js" });
for (let i = 0; i < 50 && !sent.some((m) => m.type === "auth"); i++) await wait(100);
await wait(800);
check(sent.some((m) => m.type === "auth"), "second load signs in with its proof");
check(!sent.some((m) => m.type === "pair"), "second load does not pair again");
check(!!findIn([body], '[data-key="k1"]'), "second load draws the deck");
// 4. The same address opened again: says it was used and keeps the pairing
sent.length = 0;
const ctx3 = { ...ctx, location: { ...location, hash: url.hash }, history: { replaceState: () => {} }, document };
ctx3.window = ctx3; vm.createContext(ctx3);
vm.runInContext(script, ctx3, { filename: "web_deck3.js" });
await wait(1500);
check(ids.message.text().includes("used or is too old"), "a used address says so: " + ids.message.text());
check(store.get("deck-browser") === kept, "a used address keeps the earlier pairing");
check(errors.length === 0, "no script errors" + (errors.length ? ": " + errors.join("\n") : ""));
pc.stdin.end();
console.log(fails.length ? fails.length + " failed" : "all passed");
process.exit(fails.length ? 1 : 0);
