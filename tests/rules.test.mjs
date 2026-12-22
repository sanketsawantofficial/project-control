// The working rules in CLAUDE.md that a check can hold cheaply: the plan's Now, Next,
// Later list names real rows, and the website has no hidden owner area.
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { ROOT, read } from "./lib.mjs";

const plan = read("docs", "plan.md");

test("Now, Next, Later names only rows the plan has", () => {
  const start = plan.indexOf("## Now, Next, Later");
  assert.ok(start >= 0, "docs/plan.md has no Now, Next, Later section");
  const end = plan.indexOf("\n## ", start + 5);
  const list = plan.slice(start, end);
  const rows = new Set([...plan.matchAll(/^\| (\d+\.\d+) \|/gm)].map((m) => m[1]));
  const named = [...list.matchAll(/\b(\d+\.\d+)\b/g)].map((m) => m[1]).filter((n) => !/^1\.0$/.test(n));
  assert.ok(named.length > 0);
  for (const number of named) assert.ok(rows.has(number), `Now, Next, Later names ${number}, which isn't a row`);
});

test("Now lists something to do, one item at a time", () => {
  const now = plan.slice(plan.indexOf("**Now**"), plan.indexOf("**Next**"));
  assert.match(now, /^1\. /m, "Now is empty");
});

test("the website has no password, hidden page or owner area", () => {
  const files = [];
  const walk = (dir) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      if (["node_modules", "dist", ".astro"].includes(entry.name)) continue;
      const path = join(dir, entry.name);
      if (entry.isDirectory()) walk(path);
      else if (/\.(astro|ts|js|mjs|html|css|md)$/.test(entry.name)) files.push(path);
    }
  };
  walk(join(ROOT, "site"));
  for (const path of files) {
    const text = readFileSync(path, "utf8");
    // offer.prompt() is the browser's own Install box (site/public/offline.js); a prompt() that asks for words stays out
    assert.doesNotMatch(text, /type=["']password["']|(?<!\boffer\.)prompt\(|crypto\.subtle|noindex/i, `${path} looks like a hidden area`);
  }
});
