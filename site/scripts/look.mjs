// One-off (test branch only): the home page in Chrome and Firefox over WebDriver, no packages.
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { netlify, sleep } from "./browser.mjs";
const [, , dist, out, which = "all", browserName, sizeName, motionName, themeName] = process.argv;
const root = (p) => fileURLToPath(new URL(p, import.meta.url));
mkdirSync(out, { recursive: true });
const PORT = 4801, HOME = `http://localhost:${PORT}/`;
const faint = readFileSync(root("./layout-walk.mjs"), "utf8").match(/function faint\(\) \{[\s\S]*?\n\}\n/)[0];
const faintAll = faint.replace(", .rig, .dimmer, .sr-only", ", .sr-only");
const { online, stop } = netlify(PORT, () => dist);
await online();
const log = [];
const say = (t) => { console.log(t); log.push(t); };
async function driver(name) {
  const port = name === "firefox" ? 4444 : 9515;
  const bin = name === "firefox" ? `${process.env.GECKOWEBDRIVER}/geckodriver` : `${process.env.CHROMEWEBDRIVER}/chromedriver`;
  const p = spawn(bin, [`--port=${port}`.replace("--port=4444", "--port"), ...(name === "firefox" ? ["4444"] : [])], { stdio: "ignore" });
  await sleep(1500);
  const call = async (m, path, body) => {
    const r = await fetch(`http://127.0.0.1:${port}${path}`, { method: m, body: body && JSON.stringify(body), headers: { "Content-Type": "application/json" } });
    const j = await r.json();
    if (j.value?.error) throw new Error(`${path}: ${j.value.message}`);
    return j.value;
  };
  return { call, kill: () => p.kill() };
}
async function session(d, name, w, h) {
  // Firefox keeps windows wide: a bigger pixel ratio gives a phone's width
  const ratio = w < 500 ? 2 : 1;
  const caps = name === "firefox"
    ? { browserName: "firefox", "moz:firefoxOptions": { args: ["-headless", `--width=${w * ratio}`, `--height=${h * ratio}`], prefs: { "layout.css.devPixelsPerPx": String(ratio) } } }
    : { browserName: "chrome", "goog:chromeOptions": { args: ["--headless=new", "--no-sandbox", "--hide-scrollbars"], ...(w < 500 ? { mobileEmulation: { deviceMetrics: { width: w, height: h, pixelRatio: 2, touch: true } } } : {}) } };
  const { sessionId } = await d.call("POST", "/session", { capabilities: { alwaysMatch: caps } });
  const at = `/session/${sessionId}`;
  const s = {
    run: (code) => d.call("POST", `${at}/execute/async`, { script: `const done = arguments[arguments.length - 1]; Promise.resolve((() => { ${code} })()).then(done, (e) => done("ERR " + e));`, args: [] }),
    open: (p) => d.call("POST", `${at}/url`, { url: HOME + p }),
    reload: () => d.call("POST", `${at}/refresh`, {}),
    shot: async (file) => writeFileSync(`${out}/${file}.png`, Buffer.from(await d.call("GET", `${at}/screenshot`), "base64")),
    end: () => d.call("DELETE", at),
  };
  if (w >= 500) {
    await d.call("POST", `${at}/window/rect`, { width: w, height: h });
    const [iw, ih] = await s.run("return [innerWidth, innerHeight]");
    await d.call("POST", `${at}/window/rect`, { width: w + (w - iw), height: h + (h - ih) });
  }
  return s;
}
const state = `return document.documentElement.dataset.theme + "/" + document.documentElement.dataset.motion + "/lamp " + (document.querySelector("#hero").classList.contains("lon") ? "on" : "off") + "/bar " + document.querySelector("#top").className + "/" + innerWidth + "x" + innerHeight`;
const press = (k) => `document.querySelector('#rig1 [data-k="${k}"]').click(); return new Promise((d) => setTimeout(d, 1500))`;
async function lampTo(s, on) {
  for (let i = 0; i < 4; i++) {
    if ((await s.run(`return document.querySelector("#hero").classList.contains("lon")`)) === on) return;
    await s.run(press("lamp"));
  }
  throw new Error("lamp");
}
async function note(s, id) {
  await sleep(900);
  await s.shot(id);
  const bad = await s.run(`return (${faint})()`), all = await s.run(`return (${faintAll})()`);
  say(`${bad.length ? "FAINT" : "ok   "} ${id} [${await s.run(state)}] ${JSON.stringify(bad)} drawn: ${JSON.stringify(all.filter((x) => !bad.includes(x)))}`);
}
async function browse(name) {
  const d = await driver(name);
  try {
    for (const [size, w, h] of [["pc", 1366, 651], ["phone", 390, 760]].filter(([n]) => !sizeName || n === sizeName)) {
      for (const motion of ["play", "still"].filter((n) => !motionName || n === motionName)) {
        const s = await session(d, name, w, h);
        const id = (x) => `${name}-${size}-${motion}-${x}`;
        try {
          await s.open("");
          for (const theme of ["light", "dark"].filter((n) => !themeName || n === themeName)) {
            const other = theme === "light" ? "dark" : "light";
            await s.run(`localStorage.setItem("theme", "${theme}"); localStorage.setItem("motion", "${motion}")`);
            await s.reload();
            await sleep(1800);
            if (motion === "play") await s.run(`const p = document.querySelector("#pause"); if (p.textContent === "Pause") p.click();`);
            await lampTo(s, true);
            await note(s, id(`${theme}-1-lamp-on`));
            await s.run(press("snap"));
            await lampTo(s, false);
            await note(s, id(`${theme}-2-lamp-off`));
            await s.run(`document.querySelector(".look").click()`);
            await note(s, id(`${theme}-3-off-then-${other}`));
            await s.run(`document.querySelector(".look").click()`);
            await sleep(900);
            if (which === "all") {
              // the rest of the page with the lamp left off
              const parts = ["#all", ".nums", "#can", "#tChat", "#real", ".free", "#start", ".faq", "#download", ".foot"];
              for (const [i, p] of parts.entries()) {
                await s.run(`document.querySelector("${p}").scrollIntoView({ behavior: "instant", block: "start" }); return new Promise((d) => setTimeout(d, 1600))`);
                await s.shot(id(`${theme}-4-${i}-${p.replace(/\W/g, "")}`));
              }
              for (let i = 0; i < 9; i++) {
                await s.run(motion === "play"
                  ? `const y = document.querySelector("#day"); scrollTo({ top: y.offsetTop + (y.offsetHeight - innerHeight) * ${i / 8}, behavior: "instant" }); return new Promise((d) => setTimeout(d, 2500))`
                  : `const c = document.querySelectorAll(".ch")[${Math.min(4, i)}]; c.scrollIntoView({ behavior: "instant" }); return new Promise((d) => setTimeout(d, 200))`);
                if (motion === "play" || i < 5) {
                  await s.shot(id(`${theme}-5-day-${i}`));
                  const bad = await s.run(`return (${faint})()`);
                  if (bad.length) say(`FAINT ${id(`${theme}-5-day-${i}`)} [${await s.run(state)}] ${JSON.stringify(bad)}`);
                }
              }
              await s.run(`scrollTo({ top: 0, behavior: "instant" }); return new Promise((d) => setTimeout(d, 900))`);
              await note(s, id(`${theme}-6-back-up-lamp-off`));
            }
            await s.reload();
            await sleep(motion === "play" ? 1500 : 600);
            await note(s, id(`${theme}-7-reloaded`));
          }
        } catch (e) { say(`ERROR ${name} ${size} ${motion}: ${e.message}`); }
        await s.end().catch(() => {});
      }
    }
  } finally { d.kill(); }
}
for (const name of ["chrome", "firefox"].filter((n) => !browserName || n === browserName)) await browse(name).catch((e) => say(`ERROR ${name}: ${e.message}`));
stop();
writeFileSync(`${out}/log-${process.argv.slice(4).join("-")}.txt`, log.join("\n") + "\n");
process.exit(0);
