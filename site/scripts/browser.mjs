// What the walks through the built website share (pwa-walk.mjs, layout-walk.mjs): a small
// Netlify that answers with netlify.toml's own headers, and a real Chrome that Node talks to
// over its debugging pipe, with no packages. CHROME=/path/to/chrome picks another Chrome.
import { spawn } from "node:child_process";
import { existsSync, readFileSync, statSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join } from "node:path";
import { fileURLToPath } from "node:url";

export const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

/** Asks again until the answer is yes, for up to 15 seconds. */
export async function until(what, ask) {
  for (let i = 0; i < 100; i++) {
    const yes = await ask().catch(() => false); // a page between two addresses can't answer
    if (yes) return yes;
    await sleep(150);
  }
  throw new Error(`Waited too long for ${what}`);
}

const TYPES = {
  ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".css": "text/css", ".json": "application/json", ".svg": "image/svg+xml",
  ".png": "image/png", ".jpg": "image/jpeg", ".webm": "video/webm", ".woff2": "font/woff2", ".webp": "image/webp", ".webmanifest": "application/manifest+json",
};

/** Serves the folder `folder()` names, until `offline()` takes it away. */
export function netlify(port, folder) {
  const everyPage = {};
  const rules = readFileSync(fileURLToPath(new URL("../../netlify.toml", import.meta.url)), "utf8").match(/for = "\/\*"\s+\[headers\.values\]([^[]*)/)[1];
  for (const [, name, value] of rules.matchAll(/^\s*([\w-]+) = "(.*)"$/gm)) everyPage[name] = value;
  let server = null;
  function answer(request, response) {
    const path = decodeURIComponent(new URL(request.url, "http://localhost").pathname);
    const tries = [path, `${path}index.html`, `${path}.html`].map((p) => join(folder(), p));
    const file = tries.find((f) => existsSync(f) && statSync(f).isFile());
    const found = file ?? join(folder(), "404.html");
    response.writeHead(file ? 200 : 404, { ...everyPage, "Content-Type": TYPES[extname(found)] ?? "application/octet-stream", "Cache-Control": "public, max-age=0, must-revalidate" });
    response.end(readFileSync(found));
  }
  return {
    async online() {
      server = createServer(answer);
      await new Promise((done) => server.listen(port, done));
    },
    async offline() {
      const closed = new Promise((done) => server.close(done));
      server.closeAllConnections();
      await closed;
    },
    stop() {
      server?.close();
      server?.closeAllConnections();
    },
  };
}

/** A Chrome with its own empty profile. `attach` gives a tab that opens addresses under `home`. */
export function chrome(profile, home, more = []) {
  const path = [process.env.CHROME, "/usr/bin/google-chrome", "/usr/bin/chromium"].find((p) => p && existsSync(p));
  if (!path) throw new Error("No Chrome here: set CHROME to its path");
  const browser = spawn(path, [
    `--user-data-dir=${profile}`, "--remote-debugging-pipe", ...more, "--no-first-run", "--no-default-browser-check", "--no-sandbox", "--window-size=1200,900", "about:blank",
    ...(process.env.DISPLAY ? [] : ["--headless"]),
  ], { stdio: ["ignore", "ignore", "ignore", "pipe", "pipe"] });

  let last = 0;
  let waiting = "";
  const answers = new Map();
  browser.stdio[4].setEncoding("utf8").on("data", (part) => {
    const lines = (waiting + part).split("\0");
    waiting = lines.pop();
    for (const line of lines) {
      const message = JSON.parse(line);
      const open = answers.get(message.id);
      if (!open) continue;
      answers.delete(message.id);
      if (message.error) open.fail(new Error(`${open.method}: ${message.error.message}`));
      else open.done(message.result);
    }
  });
  function send(method, params = {}, sessionId) {
    const id = ++last;
    browser.stdio[3].write(`${JSON.stringify({ id, method, params, sessionId })}\0`);
    return new Promise((done, fail) => answers.set(id, { method, done, fail }));
  }

  async function attach(targetId) {
    const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
    const tab = {
      targetId,
      send: (method, params) => send(method, params, sessionId),
      async run(code) {
        const got = await tab.send("Runtime.evaluate", { expression: code, awaitPromise: true, returnByValue: true, userGesture: true });
        if (got.exceptionDetails) throw new Error(got.exceptionDetails.exception?.description ?? got.exceptionDetails.text);
        return got.result.value;
      },
      async open(path) {
        await tab.run("window.beforeThis = true"); // so the page we leave isn't taken for the new one
        await tab.send("Page.navigate", { url: new URL(path, home).href });
        await until(`${path} to open`, () => tab.run(`document.readyState === "complete" && !window.beforeThis && location.href !== "about:blank"`));
      },
    };
    await tab.send("Page.enable");
    return tab;
  }
  return { send, attach, kill: () => browser.kill() };
}
