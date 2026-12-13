// The 10-second clip of the website's try-it deck (plan 3.9): mute, start talking, Mic
// Guard warns, unmute, Panic, Undo. Records the real #try section of the built site with
// Playwright, then ffmpeg trims it and makes it small (VP9, under 300 KB), with a still
// picture for Reduce motion. Needs the site built (cd site && npm run build), Playwright
// and ffmpeg.
//
//     npm run try-clip
import { spawn, spawnSync } from "node:child_process";
import { createRequire } from "node:module";
import { mkdtempSync, readdirSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { ROOT } from "./product.mjs";

const { chromium } = createRequire(import.meta.url)("playwright");
const SITE = join(ROOT, "site");
const IMG = join(SITE, "public", "img");
const PORT = 4329;
const URL = `http://localhost:${PORT}/`;

const server = spawn("npx", ["--no-install", "astro", "preview", "--port", String(PORT)], { cwd: SITE, stdio: "ignore" });
const folder = mkdtempSync(join(tmpdir(), "try-clip-"));
try {
  await new Promise((done) => setTimeout(done, 4000));
  const browser = await chromium.launch();
  const probe = await browser.newPage({ viewport: { width: 1200, height: 900 } });
  await probe.goto(URL, { waitUntil: "load" });
  const box = await probe.evaluate(() => {
    const stage = document.querySelector("#try .try-stage");
    const { width, height } = stage.getBoundingClientRect();
    return { width: Math.ceil(width) + 32, height: Math.ceil(height) + 32 };
  });
  await probe.close();
  const context = await browser.newContext({ viewport: box, recordVideo: { dir: folder, size: box } });
  const page = await context.newPage();
  await page.goto(URL, { waitUntil: "load" });
  await page.addStyleTag({
    content:
      "#try .try-stage { position: fixed; inset: 16px; z-index: 9999; margin: 0 } body { overflow: hidden } " +
      "body * { visibility: hidden } #try .try-stage, #try .try-stage * { visibility: visible } .try-banner[hidden] { visibility: hidden !important }",
  });
  const tap = async (selector, wait) => {
    await page.click(selector);
    await page.waitForTimeout(wait);
  };
  await page.waitForTimeout(900);
  await tap('#try [data-try="scene"][data-scene="chat"]', 1100);
  await tap('#try .try-dock [data-try="mic"]', 900);
  await tap('#try [data-try="talk"]', 1700);
  await tap('#try .try-banner [data-try="mic"]', 1100);
  await tap('#try [data-try="panic"]', 2000);
  await tap('#try [data-try="panic"]', 1200);
  await context.close();
  await browser.close();
  const raw = join(folder, readdirSync(folder).find((name) => name.endsWith(".webm")));
  const clip = join(IMG, "try-clip.webm");
  const ffmpeg = (args) => {
    const done = spawnSync("ffmpeg", ["-v", "error", "-y", ...args], { stdio: "inherit" });
    if (done.status !== 0) process.exit(done.status ?? 1);
  };
  // The page loads in the first 1.4 s: cut it
  ffmpeg(["-ss", "1.4", "-i", raw, "-t", "10", "-vf", "scale=960:-2,fps=24", "-c:v", "libvpx-vp9", "-b:v", "0", "-crf", "40", "-row-mt", "1", "-an", clip]);
  // The still: Mic Guard's warning on screen
  ffmpeg(["-ss", "4.2", "-i", clip, "-frames:v", "1", "-q:v", "4", join(IMG, "try-clip.jpg")]);
  const size = statSync(clip).size;
  console.log(`site/public/img/try-clip.webm: ${Math.round(size / 1024)} KB`);
  if (size > 300 * 1024) {
    console.error("Over 300 KB: make it shorter or raise -crf");
    process.exit(1);
  }
} finally {
  server.kill();
  rmSync(folder, { recursive: true, force: true });
}
