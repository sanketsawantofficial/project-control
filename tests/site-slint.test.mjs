// Slint's Royalty-free licence (section 2(b)) is met by its badge on the download page.
// The PC app shows no Slint notice of its own, so the badge must stay on the page the app
// is downloaded from, be Slint's own image, and link to the licences page that names Slint.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { ROOT, read } from "./lib.mjs";

// Slint's MadeWithSlint-logo-whitebg.png (github.com/slint-ui/slint, logo/), unchanged
const BADGE_SHA256 = "6edb9b815f94ff9065edbf062a4d1756d43eb3778f94310315259e413260bab6";

test("the badge is Slint's own image", () => {
  const data = readFileSync(join(ROOT, "site", "public", "img", "made-with-slint.png"));
  assert.deepEqual([...data.subarray(0, 8)], [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
  assert.deepEqual([data.readUInt32BE(16), data.readUInt32BE(20)], [424, 194]);
  assert.equal(createHash("sha256").update(data).digest("hex"), BADGE_SHA256);
});

test("the download page shows the badge, linked to the licences", () => {
  const page = read("site", "src", "pages", "index.astro");
  assert.ok(page.includes('href="licenses.html#slint"'));
  assert.ok(page.includes('src="img/made-with-slint.png" alt="Made with Slint"'));
});

test("the licences page names Slint and its licence", () => {
  const text = read("site", "src", "legal", "licenses.md");
  assert.ok(text.includes('<h2 id="slint">'));
  assert.ok(text.includes("img/made-with-slint.png"));
  assert.ok(text.includes("Slint Royalty-free Licence 2.0"));
});

test("the app no longer carries the notice", () => {
  assert.ok(!read("pc", "app", "ui", "about.slint").includes("AboutSlint"));
});

test("the website says how to report a security problem, with a date it runs out (plan 8.9)", () => {
  const text = readFileSync(new URL("../site/public/.well-known/security.txt", import.meta.url), "utf8");
  assert.match(text, /^Contact: https:\/\//m);
  const expires = text.match(/^Expires: (.+)$/m);
  assert.ok(expires, "an Expires line");
  assert.ok(new Date(expires[1]) > new Date(), "security.txt has run out: move its Expires date");
});
