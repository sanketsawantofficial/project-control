import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { flags, phoneWords, slintWords } from "../scripts/strings.mjs";

test("the string table reads both apps and flags what the voice table forbids (plan 4.27)", () => {
  assert.deepEqual(flags("Clip saved"), []);
  assert.ok(flags("Success! Saved").includes("exclamation mark"));
  assert.ok(flags("ERROR: audio input muted").includes("system word"));
  assert.ok(flags("Save the the deck").includes("doubled word"));
  assert.ok(flags("Open Stream Deck").includes("word we don't use"));
  assert.ok(flags("Save Your Deck").includes("Title Case"));
  assert.deepEqual(slintWords('Button { text: "Save deck"; description: "Saves it"; } Rectangle { x: 4px; }'), ["Save deck", "Saves it"]);
  assert.deepEqual(phoneWords('    "Close" to "बंद करें",\n'), [["Close", "बंद करें"]]);
});

test("no word in either app breaks the voice rules", () => {
  const table = readFileSync(new URL("../docs/strings.md", import.meta.url), "utf8");
  assert.match(table, /, 0 flagged\./, "run npm run strings and fix the flagged words");
});
