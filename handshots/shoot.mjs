// Test branch only: pages to pictures with the runner's Chrome. shoot.mjs jobs.json out/
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
const [jobsFile, out] = process.argv.slice(2);
const jobs = JSON.parse(readFileSync(jobsFile, "utf8"));
mkdirSync(out, { recursive: true });
const chrome = spawn("/usr/bin/google-chrome", ["--headless=new", "--no-sandbox", "--hide-scrollbars", "--allow-file-access-from-files", "--remote-debugging-pipe", `--user-data-dir=${mkdtempSync(join(tmpdir(), "shoot-"))}`, "about:blank"], { stdio: ["ignore", "ignore", "ignore", "pipe", "pipe"] });
let id = 0, rest = ""; const wait = new Map(); const loaded = new Set();
chrome.stdio[4].setEncoding("utf8").on("data", (part) => {
  rest += part; let at;
  while ((at = rest.indexOf("\0")) >= 0) {
    const m = JSON.parse(rest.slice(0, at)); rest = rest.slice(at + 1);
    if (m.id && wait.has(m.id)) { const { ok, no } = wait.get(m.id); wait.delete(m.id); m.error ? no(new Error(JSON.stringify(m.error))) : ok(m.result); }
    if (m.method === "Page.loadEventFired") loaded.add(m.sessionId);
  }
});
const send = (method, params = {}, sessionId) => new Promise((ok, no) => { id += 1; wait.set(id, { ok, no }); chrome.stdio[3].write(JSON.stringify({ id, method, params, sessionId }) + "\0"); });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
for (const job of jobs) {
  const { targetId } = await send("Target.createTarget", { url: "about:blank" });
  const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
  await send("Page.enable", {}, sessionId);
  await send("Emulation.setDeviceMetricsOverride", { width: job.w, height: job.h, deviceScaleFactor: job.scale ?? 1, mobile: false }, sessionId);
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: job.dark ? "dark" : "light" }, { name: "prefers-reduced-motion", value: "reduce" }] }, sessionId);
  await send("Page.navigate", { url: job.url }, sessionId);
  for (let i = 0; i < 60 && !loaded.has(sessionId); i += 1) await sleep(100);
  await sleep(500);
  if (job.run) { const r = await send("Runtime.evaluate", { expression: job.run, returnByValue: true }, sessionId); console.log(job.name, JSON.stringify(r.result.value)); await sleep(300); }
  const { cssContentSize } = await send("Page.getLayoutMetrics", {}, sessionId);
  const height = job.full ? Math.ceil(cssContentSize.height) : job.h;
  if (job.full) { await send("Emulation.setDeviceMetricsOverride", { width: job.w, height, deviceScaleFactor: job.scale ?? 1, mobile: false }, sessionId); await sleep(300); }
  const { data } = await send("Page.captureScreenshot", { format: "png" }, sessionId);
  writeFileSync(join(out, `${job.name}.png`), Buffer.from(data, "base64"));
  console.log(job.name, job.w, height, "wide content:", cssContentSize.width);
  await send("Target.closeTarget", { targetId });
}
chrome.kill();
