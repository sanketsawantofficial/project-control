// The Compare page (site/src/lib/rivals.ts): every fact has an answer for each app, every
// rival has its maker's own page as a source, and Elgato's name is used as docs/brand.md says.
import assert from "node:assert/strict";
import { test } from "node:test";
import { read } from "./lib.mjs";

const facts = read("site", "src", "lib", "rivals.ts");
const page = read("site", "src", "pages", "compare.astro");
const list = (name) => facts.slice(facts.indexOf(`export const ${name}`), facts.indexOf("\n];", facts.indexOf(`export const ${name}`)));

test("every fact has one answer for each app", () => {
  const apps = [...list("apps").matchAll(/^    short: /gm)].length;
  const answers = [...list("facts").matchAll(/answers: \[([\s\S]*?)\]/g)].map(([, body]) => [...body.matchAll(/"(?:[^"\\]|\\.)*"/g)].length);
  assert.ok(apps >= 3 && answers.length >= 5);
  for (const count of answers) assert.equal(count, apps);
});

test("every rival's facts come from its maker's own pages, read on a real day", () => {
  const makers = ["help.elgato.com", "www.elgato.com", "www.touch-portal.com", "macro-deck.app", "play.google.com"];
  const sources = [...list("apps").matchAll(/url: "([^"]+)"/g)].map((m) => new URL(m[1]));
  assert.ok(sources.length >= 3);
  for (const url of sources) assert.ok(url.protocol === "https:" && makers.includes(url.host), `${url} isn't a maker's page`);
  const checked = facts.match(/CHECKED = "(\d{4}-\d{2}-\d{2})"/)[1];
  assert.ok(!Number.isNaN(Date.parse(checked)) && Date.parse(checked) <= Date.now());
});

test("Elgato's product has its whole name, and its owner is named once", () => {
  for (const line of (facts + page).split("\n")) if (/stream deck/i.test(line) && !/https?:/.test(line)) assert.match(line, /Elgato|Corsair/);
  assert.equal(page.split("Stream Deck is a trademark of Corsair Memory, Inc.").length, 2);
});
