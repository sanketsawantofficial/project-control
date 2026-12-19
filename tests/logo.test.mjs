// The logo (plan 4.35): every file scripts/logo.mjs writes is up to date, and the key's
// outline keeps a straight piece on both sides of its open corner at both sizes.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { files, slintBlock, SLINT, GEO } from "../scripts/logo.mjs";

const read = (path) => readFileSync(new URL(`../${path}`, import.meta.url), "utf8");

test("the logo's files match scripts/logo.mjs (run node scripts/logo.mjs)", () => {
  for (const [path, text] of Object.entries(files)) assert.equal(read(path), text, path);
  assert.ok(read(SLINT).includes(slintBlock), `${SLINT}: the Mark is out of date`);
});

test("the outline stops after its corners, before the KZ", () => {
  for (const [name, g] of Object.entries(GEO)) {
    const h = g.line / 2, a = g.inset + h, b = 512 - g.inset - h, r = (512 - 2 * g.inset) * 0.16;
    const gapX = b - g.kz - g.gapX, gapY = b - (g.kz * 263) / 533 - g.gapY;
    assert.ok(gapX > a + r, `${name}: the bottom edge ends inside its corner`);
    assert.ok(gapY > a + r, `${name}: the right edge ends inside its corner`);
    assert.ok(gapX + h < g.right - g.kz, `${name}: the bottom edge runs into the KZ`);
  }
});
