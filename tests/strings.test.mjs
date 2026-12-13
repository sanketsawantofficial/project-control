import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { flags, phoneMissing, phoneWords, slintWords, table } from "../scripts/strings.mjs";

const UI = new URL("../phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui/", import.meta.url);

test("the string table reads both apps and flags what the voice table forbids (plan 4.27)", () => {
  assert.deepEqual(flags("Clip saved"), []);
  assert.ok(flags("Success! Saved").includes("exclamation mark"));
  assert.ok(flags("ERROR: audio input muted").includes("system word"));
  assert.ok(flags("Save the the deck").includes("doubled word"));
  assert.ok(flags("Open Stream Deck").includes("word we don't use"));
  assert.ok(flags("Save Your Deck").includes("Title Case"));
  assert.deepEqual(slintWords('Button { text: "Save deck"; description: "Saves it"; } Rectangle { x: 4px; }'), ["Save deck", "Saves it"]);
  assert.deepEqual(phoneWords('    "Close" to "बंद करें",\n'), [["Close", "बंद करें"]]);
  assert.deepEqual(phoneMissing([["A.kt", 'Chip("Rename", true) t("Close")']], new Set(["Close"])), ["A.kt: Rename"]);
});

test("no word in either app breaks the voice rules, and the table is up to date", () => {
  const fresh = table();
  assert.equal(fresh.flagged, 0, "fix the flagged words (npm run strings lists them)");
  assert.equal(readFileSync(new URL("../docs/strings.md", import.meta.url), "utf8"), fresh.text, "run npm run strings");
});

test("every phone word has its Hindi", () => {
  const known = new Set(phoneWords(readFileSync(new URL("Words.kt", UI), "utf8")).map(([english]) => english));
  const sources = readdirSync(UI)
    .filter((name) => name.endsWith(".kt") && name !== "Words.kt")
    .map((name) => [name, readFileSync(new URL(name, UI), "utf8")]);
  assert.deepEqual(phoneMissing(sources, known), []);
});
