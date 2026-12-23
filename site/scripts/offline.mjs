// After Astro has built the pages: writes into dist/sw.js which files the offline copy holds
// and a number made from every built file, so any change to the site makes browsers fetch a
// fresh copy and drop the old one (site/public/sw.js says how they are used).
import { createHash } from "node:crypto";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

/** What every visitor keeps: the home page, its look, and the page for "not saved". */
const FIRST = [
  "/index.html", "/lite.html", "/offline.html", "/site.css", "/design.css", "/home.css", "/lite.css", "/slow.js",
  "/home-data.js", "/home.js", "/site.js", "/theme.js", "/offline.js", "/logo.svg", "/icon-192.png", "/manifest.webmanifest",
];

/** Never in the copy: the downloads, the version check, the worker itself, the not-found page. */
const NEVER = [/^\/downloads\//, /^\/\./, /^\/version\.json$/, /^\/sw\.js$/, /^\/404\.html$/, /^\/sitemap\.xml$/, /\.txt$/];

/** Every built file as an address, sorted. */
function addresses(folder) {
  return readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => "/" + relative(folder, join(entry.parentPath, entry.name)).split(sep).join("/"))
    .sort();
}

/** The three lines at the top of sw.js, for the site built in `folder`. */
export function offlineCopy(folder) {
  const all = addresses(folder);
  const missing = FIRST.filter((path) => !all.includes(path));
  if (missing.length) throw new Error(`The offline copy needs ${missing.join(", ")}`);
  const hash = createHash("sha256");
  for (const path of all) {
    if (path === "/sw.js") continue;
    hash.update(path).update("\0").update(readFileSync(join(folder, path)));
  }
  const kept = all.filter((path) => !NEVER.some((rule) => rule.test(path)));
  const fonts = kept.filter((path) => path.startsWith("/fonts/"));
  const drawings = kept.filter((path) => path.startsWith("/img/home/"));
  const first = [...FIRST, ...fonts, ...drawings];
  return { build: hash.digest("hex").slice(0, 12), first, rest: kept.filter((path) => !first.includes(path)) };
}

/** Puts them into the text of sw.js. */
export function fillIn(worker, { build, first, rest }) {
  let text = worker;
  for (const [name, value] of Object.entries({ BUILD: build, FIRST: first, REST: rest })) {
    const line = new RegExp(`^var ${name} = .*;$`, "m");
    if (!line.test(text)) throw new Error(`sw.js has no "var ${name}" line`);
    text = text.replace(line, () => `var ${name} = ${JSON.stringify(value)};`);
  }
  return text;
}

/** The Astro integration (astro.config.mjs). */
export default function offline() {
  return {
    name: "offline-copy",
    hooks: {
      "astro:build:done": ({ dir, logger }) => {
        const folder = fileURLToPath(dir);
        const copy = offlineCopy(folder);
        const file = join(folder, "sw.js");
        writeFileSync(file, fillIn(readFileSync(file, "utf8"), copy));
        logger.info(`build ${copy.build}: ${copy.first.length} files for every visitor, ${copy.rest.length} more once installed`);
      },
    },
  };
}
