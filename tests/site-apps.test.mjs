// The home page says how many apps and services the app knows by name (site/src/lib/actions.ts).
// Each name has to be somewhere in the PC app's or the phone app's own code, so the number
// can't promise an app nobody wrote keys, chat or lights for.
import assert from "node:assert/strict";
import { test } from "node:test";
import { ours, read, rel } from "./lib.mjs";

const list = read("site", "src", "lib", "actions.ts").match(/export const APPS = \{([\s\S]*?)\n\};/)[1];
const apps = [...list.matchAll(/"([^"]+)"/g)].map(([, name]) => name);

test("every app the website names is in the app's own code", () => {
  assert.ok(apps.length > 10, "the website's list of apps can't be read");
  assert.equal(new Set(apps).size, apps.length, "an app is named twice");
  const code = [...ours("*.rs"), ...ours("*.slint")].filter((path) => rel(path).startsWith("pc/")).map((path) => read(rel(path)).toLowerCase()).join("\n");
  assert.deepEqual(apps.filter((name) => !code.includes(name.toLowerCase())), []);
});
