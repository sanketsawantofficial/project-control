// The logo (plan 4.35): every file scripts/logo.mjs writes is up to date, and the key's
// outline keeps a straight piece on both sides of its open corner at both sizes.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { files, blocks, hatOn, GEO } from "../scripts/logo.mjs";

const read = (path) => readFileSync(new URL(`../${path}`, import.meta.url), "utf8");

test("the logo's files match scripts/logo.mjs (run node scripts/logo.mjs)", () => {
  for (const [path, text] of Object.entries(files)) assert.equal(read(path), text, path);
  for (const [path, block] of Object.entries(blocks)) assert.ok(read(path).includes(block), `${path}: its logo.mjs block is out of date`);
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

test("the Christmas hat sits on the outline's top right corner, tilted, inside the bar around it", () => {
  for (const [name, g] of Object.entries(GEO)) {
    const shapes = Object.fromEntries(hatOn(g));
    const points = (d) => [...d.matchAll(/(-?[\d.]+) (-?[\d.]+)(?=[A-Z]|$)/g)].map(([, x, y]) => [+x, +y]);
    const all = points(shapes.cloth + shapes.fur), xs = all.map(([x]) => x), ys = all.map(([, y]) => y);
    // Worn, not floating: the fur band crosses the outline's own corner
    const top = 46.08 + 0.82 * g.inset, right = 512 - top;
    const band = points(shapes.fur).slice(0, 4), left = band[0], end = band[1];
    assert.ok(end[1] > left[1] + 20, `${name}: the band isn't tilted to the right`);
    assert.ok(left[0] < right - 40 && end[0] > right && left[1] < top && end[1] > top, `${name}: the band is off the corner`);
    // A 32 px logo in a bar with an 11 px gap to the name: the hat stays clear of the name
    assert.ok(Math.max(...xs) < 512 + 60 && Math.min(...ys) > -80, `${name}: the hat sticks out too far`);
  }
});
