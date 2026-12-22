// The website's security header (netlify.toml) lets a page use only its own style and
// script files. A style or script written inside a page works on this computer and does
// nothing on the live site: that left the light version plain and the bar keys empty.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { ROOT, read } from "./lib.mjs";

/** Every page and part the website is made from. */
function pages(folder = join(ROOT, "site", "src")) {
  return readdirSync(folder, { recursive: true }).filter((name) => /\.(astro|md)$/.test(name)).map((name) => join(folder, name));
}

/** What a page's markup must not hold. */
function inside(source) {
  const markup = source.replace(/^---\n[\s\S]*?\n---/, "").replace(/```[\s\S]*?```/g, "");
  const found = [];
  if (/<[a-z][^>]*\sstyle=/i.test(markup)) found.push('style="…"');
  if (/<style\b/i.test(markup)) found.push("<style>");
  if (/<[a-z][^>]*\son[a-z]+=/i.test(markup)) found.push('onclick="…" or another on…');
  for (const [tag] of markup.matchAll(/<script\b[^>]*>/gi)) if (!/\bsrc=/.test(tag)) found.push(tag);
  return found;
}

test("the header still allows only the site's own files", () => {
  assert.match(read("netlify.toml"), /style-src 'self'; script-src 'self'/);
});

test("no page has a style or script written inside it", () => {
  const all = pages();
  assert.ok(all.length > 10, "the website's pages weren't found");
  const wrong = all.flatMap((file) => inside(readFileSync(file, "utf8")).map((what) => `${file.slice(ROOT.length + 1)}: ${what}`));
  assert.deepEqual(wrong, []);
});

test("the check itself sees each kind", () => {
  assert.equal(inside('<b style="--fill:60%">').length, 1);
  assert.equal(inside('<a onclick="go()">').length, 1);
  assert.equal(inside("<style>a{}</style><script>go()</script>").length, 2);
  assert.deepEqual(inside('<script is:inline src="slow.js"></script><p class="fill-60">'), []);
});
