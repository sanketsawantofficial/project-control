// Looks at every page of the built website in a real Chrome and fails when words lie over
// other words, a page is wider than its window, or words are too close in colour to what is
// behind them:
//
//   npm run build && node scripts/layout-walk.mjs     CHROME=/path/to/chrome picks another
//
// At the window sizes people have (a 1366 x 768 laptop leaves a page only about 650 px of
// height), with movement on and off: on 24 December 2026 the owner's laptop showed the home
// page's headline printed over the line under it, because each was placed from its own end.
// On 28 December 2026 it showed the headline black on black: the lamp was off in the light
// look, and only the room had gone dark.
import { mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { chrome, netlify, sleep, until } from "./browser.mjs";

const PORT = 4798;
const HOME = `http://localhost:${PORT}/`;
const dist = fileURLToPath(new URL("../dist/", import.meta.url));
const LAPTOP = [1366, 651];
const PHONE = [390, 760];
const SIZES = [LAPTOP, [1536, 730], [1280, 600], [1920, 945], [1024, 700], [900, 640], PHONE, [320, 568]];

/** In the page: pairs of words whose letters cross, when nothing filled lies between them. */
function crossing() {
  const seen = (e) => {
    if (!e.checkVisibility({ visibilityProperty: true })) return false; // a closed question's answer too
    for (let x = e; x; x = x.parentElement) if (Number(getComputedStyle(x).opacity) < 0.15) return false;
    return true;
  };
  const cut = (e, box) => {
    for (let x = e; x && x !== document.body; x = x.parentElement) {
      const s = getComputedStyle(x);
      if (s.overflowY !== "visible") {
        const r = x.getBoundingClientRect();
        box = { l: Math.max(box.l, r.left), t: Math.max(box.t, r.top), r: Math.min(box.r, r.right), b: Math.min(box.b, r.bottom) };
      }
      if (s.position === "fixed") break;
    }
    return box;
  };
  const lines = [];
  const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) {
    const words = walk.currentNode;
    const e = words.parentElement;
    // In the drawn PC and phone (.rig) one thing lies on another on purpose
    if (!words.textContent.trim() || e.closest("script, style, noscript, textarea, .rig") || !seen(e)) continue;
    const size = parseFloat(getComputedStyle(e).fontSize);
    const range = document.createRange();
    range.selectNodeContents(words);
    for (const r of range.getClientRects()) {
      const room = Math.max(0, (r.height - size) / 2);
      const box = cut(e, { l: r.left, t: r.top + room, r: r.right, b: r.bottom - room });
      if (box.r - box.l > 2 && box.b - box.t > 2 && box.b > 0 && box.t < innerHeight) lines.push({ ...box, e, words: words.textContent.trim().slice(0, 30), bar: !!e.closest(".top") });
    }
  }
  const filled = (e) => {
    const s = getComputedStyle(e);
    return s.backgroundImage !== "none" || !/^(transparent|rgba\(.*, 0\))$/.test(s.backgroundColor);
  };
  const found = new Set();
  lines.forEach((a, i) => {
    for (const b of lines.slice(i + 1)) {
      if (a.e === b.e || a.bar !== b.bar) continue;
      const left = Math.max(a.l, b.l), right = Math.min(a.r, b.r), top = Math.max(a.t, b.t), bottom = Math.min(a.b, b.b);
      if (right - left <= 3 || bottom - top <= 6) continue;
      const there = document.elementsFromPoint((left + right) / 2, (top + bottom) / 2);
      const [first, second] = [a, b].map(({ e }) => there.findIndex((x) => x === e || e.contains(x) || x.contains(e))).sort((x, y) => x - y);
      if (!there.slice(Math.max(0, first), second).some(filled)) found.add(`"${a.words}" over "${b.words}"`);
    }
  });
  return [...found].slice(0, 5);
}

/** In the page: words that don't reach 4.5 to 1 on what is behind them (3 to 1 when large). */
function faint() {
  const read = (colour) => {
    const [r, g, b, a = 1] = colour.match(/[\d.]+/g).map(Number);
    return { r, g, b, a };
  };
  const over = (top, under) => ({ ...Object.fromEntries(["r", "g", "b"].map((c) => [c, top[c] * top.a + under[c] * (1 - top.a)])), a: 1 });
  const light = (colour) => {
    const [r, g, b] = [colour.r, colour.g, colour.b].map((c) => (c / 255 <= 0.03928 ? c / 255 / 12.92 : ((c / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  /** What an element's words sit on: its own fill, or the first solid one around it. */
  const behind = (e) => {
    const fills = [];
    for (let x = e; x; x = x.parentElement) {
      const s = getComputedStyle(x);
      if (s.backgroundImage !== "none") return null; // a picture: not for this check
      const fill = read(s.backgroundColor);
      if (fill.a > 0) fills.push(fill);
      if (fill.a === 1) break;
    }
    return fills.reverse().reduce((under, top) => over(top, under), { r: 255, g: 255, b: 255, a: 1 });
  };
  const found = new Set();
  const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) {
    const e = walk.currentNode.parentElement;
    const words = walk.currentNode.textContent.trim();
    // The drawn PC and phone keep their own colours, and home.js turns the dimmer's as it fills
    if (!words || e.closest("script, style, noscript, .rig, .dimmer, .sr-only") || !e.checkVisibility({ visibilityProperty: true })) continue;
    let clear = 1;
    for (let x = e; x; x = x.parentElement) clear *= Number(getComputedStyle(x).opacity);
    const back = clear < 1 ? null : behind(e); // coming or going
    if (!back) continue;
    const { color, fontSize, fontWeight } = getComputedStyle(e);
    const size = parseFloat(fontSize);
    const [high, low] = [light(over(read(color), back)), light(back)].sort((x, y) => y - x);
    const ratio = (high + 0.05) / (low + 0.05);
    if (ratio < (size >= 24 || (size >= 18.66 && Number(fontWeight) >= 700) ? 3 : 4.5)) found.add(`"${words.slice(0, 30)}" ${ratio.toFixed(1)} to 1`);
  }
  return [...found];
}

const scratch = mkdtempSync(join(tmpdir(), "layout-walk-"));
const { online, stop } = netlify(PORT, () => dist);
const { send, attach, kill } = chrome(join(scratch, "profile"), HOME);
let failed = 0;
function check(what, good, seen) {
  console.log(`${good ? "ok  " : "FAIL"} ${what}${good ? "" : `: ${JSON.stringify(seen)}`}`);
  if (!good) failed++;
}

/** The device's own setting; the home page draws itself anew when it changes. */
async function movement(tab, still) {
  await tab.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: still ? "reduce" : "no-preference" }] });
  await sleep(300);
  await until("the page to settle", () => tab.run(`document.readyState === "complete"`));
}

/** One page at some sizes: what is wrong with it, from top to bottom. */
async function look(tab, path, sizes, still) {
  const wrong = [];
  await movement(tab, still);
  for (const [width, height] of sizes) {
    await tab.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
    await tab.open(path);
    await tab.run("document.fonts.ready.then(() => true)");
    await sleep(still ? 80 : 1600); // the first screen's words come up in 1.5 seconds
    const tall = await tab.run("document.documentElement.scrollHeight");
    const wide = await tab.run("document.documentElement.scrollWidth - innerWidth");
    if (wide > 0) wrong.push(`${width} x ${height}: ${wide} px too wide`);
    for (let y = 0; y < tall; y += Math.round(height * 0.8)) {
      await tab.run(`scrollTo({ top: ${y}, behavior: "instant" }), new Promise((done) => setTimeout(() => done(true), ${still ? 20 : 260}))`);
      for (const words of await tab.run(`(${crossing})()`)) wrong.push(`${width} x ${height}, ${y} px down: ${words}`);
    }
  }
  return [...new Set(wrong)];
}

/** The home page in both looks, the lamp over the desk on and off: words that can't be read. */
async function lamp(tab, [width, height], still) {
  const wrong = [];
  await movement(tab, still);
  await tab.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  await tab.run(`localStorage.setItem("theme", "light")`);
  await tab.open("");
  // Off and on in the light look; then the look turns while the lamp is off
  for (const [on, press] of [[true, ""], [false, "lamp"], [true, "lamp"], [false, "lamp"], [false, "look"], [true, "lamp"]]) {
    if (press === "look") await tab.run(`document.querySelector(".look").click()`);
    // The page plays by itself until a key is pressed, so its own press may have come first
    await until("the lamp", () => tab.run(`(() => {
      const right = document.querySelector("#hero").classList.contains("lon") === ${on};
      if (!right) document.querySelector('#rig1 [data-k="lamp"]').click();
      return right || new Promise((done) => setTimeout(() => done(false), 600));
    })()`));
    await sleep(1000); // the room takes 0.7 seconds to turn
    const now = await tab.run(`document.documentElement.dataset.theme + " look, lamp " + (document.querySelector("#hero").classList.contains("lon") ? "on" : "off")`);
    for (const words of await tab.run(`(${faint})()`)) wrong.push(`${width} x ${height}, ${now}: ${words}`);
  }
  await tab.run(`localStorage.removeItem("theme")`);
  return [...new Set(wrong)];
}

try {
  await online();
  const { targetId } = await send("Target.createTarget", { url: "about:blank" });
  const tab = await attach(targetId);
  // Every size with no movement; with it, the sizes of a laptop and a phone (each takes longer)
  for (const still of [true, false]) {
    const wrong = await look(tab, "", still ? SIZES : [LAPTOP, [1536, 730], PHONE], still);
    check(`the home page with movement ${still ? "off" : "on"}: no words over words, nothing too wide`, wrong.length === 0, wrong);
  }
  const pages = readdirSync(dist, { recursive: true }).filter((name) => name.endsWith(".html") && name !== "index.html").sort();
  const wrong = [];
  for (const name of pages) wrong.push(...(await look(tab, name, [LAPTOP, PHONE, [320, 568]], true)).map((what) => `${name} at ${what}`));
  check(`the other ${pages.length} pages: the same`, wrong.length === 0, wrong);

  // The lamp turns the first screen dark in the light look too: its words must turn with it
  for (const still of [true, false]) {
    const dim = [...(await lamp(tab, LAPTOP, still)), ...(await lamp(tab, PHONE, still))];
    check(`the home page with movement ${still ? "off" : "on"}: every word reads, light and dark, lamp on and off`, dim.length === 0, dim);
  }

  // With movement off the day keeps its pictures, and the visitor can turn movement on, and off again
  await movement(tab, true);
  await tab.send("Emulation.setDeviceMetricsOverride", { width: 1366, height: 651, deviceScaleFactor: 1, mobile: false });
  await tab.open("");
  const hours = await tab.run(`[...document.querySelectorAll(".ch")].map((h) => h.querySelector(".rig .pc")?.getBoundingClientRect().width > 300)`);
  check("with movement off, each hour of the day has its picture", hours.length === 5 && hours.every(Boolean), hours);
  await tab.run(`document.getElementById("pause").click()`);
  await until("the page to move", () => tab.run(`document.documentElement.dataset.motion === "play" && document.readyState === "complete" && !document.body.classList.contains("still") && !!document.querySelector("#rig2 .pc")`));
  check("Turn movement on does, for this visitor", true);
  await tab.open("guide.html");
  check("and the other pages follow", (await tab.run("document.documentElement.dataset.motion")) === "play");
  await tab.run(`document.querySelector('.motion-switch [data-choice="still"]').click()`);
  await tab.open("");
  check("Movement off in the footer turns it off again", await tab.run(`document.body.classList.contains("still")`));
} catch (error) {
  check(error.message, false);
} finally {
  kill();
  stop();
  await sleep(500);
  rmSync(scratch, { recursive: true, force: true, maxRetries: 5 });
}
console.log(failed ? `${failed} failed` : "Every page keeps its words apart, and they can be read");
process.exit(failed ? 1 : 0);
