// The Microsoft Store package (scripts/store-package.mjs): a version the store takes, a
// manifest with nothing left to fill in, and only the ports and rights the app uses.
import assert from "node:assert/strict";
import { test } from "node:test";
import { fill, linkPorts, storeVersion, words } from "../scripts/store-package.mjs";
import { compare } from "../scripts/semver.mjs";
import { read } from "./lib.mjs";

const manifest = () => fill(read("pc", "store", "AppxManifest.xml"), words());

test("a newer version is always a higher store version, ending in 0", () => {
  const order = ["1.0.0-beta.2", "1.0.0-beta.11", "1.0.0-rc.1", "1.0.0", "1.0.1-beta.1", "1.0.1", "1.1.0", "2.0.0"];
  const numbers = order.map((v) => storeVersion(v).split(".").map(Number));
  for (let i = 1; i < order.length; i += 1) {
    assert.ok(compare(order[i - 1], order[i]) < 0);
    const at = numbers[i].findIndex((n, k) => n !== numbers[i - 1][k]);
    assert.ok(numbers[i][at] > numbers[i - 1][at], `${order[i]} after ${order[i - 1]}`);
  }
  assert.equal(storeVersion("1.0.0-beta.11"), "1.0.111.0");
  assert.throws(() => storeVersion("0.76.0"), /can't take/);
  assert.throws(() => storeVersion("1.0.65"), /can't take/);
});

test("every word of the manifest is filled in, safely", () => {
  assert.doesNotMatch(manifest(), /\{\{|\}\}/);
  assert.equal(fill('<a b="{{X}}"/>', { X: 'R&D "<1>"' }), '<a b="R&amp;D &quot;&lt;1&gt;&quot;"/>');
  assert.throws(() => fill("{{MISSING}}", {}), /Nothing to put/);
});

test("the firewall opens only the link's ports, only on private networks", () => {
  const { first, last } = linkPorts(read("pc", "link", "src", "server.rs"));
  const rules = [...manifest().matchAll(/<desktop2:Rule [^>]+>/g)].map((m) => m[0]);
  assert.equal(rules.length, 2);
  assert.ok(rules[0].includes(`LocalPortMin="${first}" LocalPortMax="${last}"`));
  for (const rule of rules) assert.match(rule, /Direction="in".*Profile="private"/);
});

test("it asks Windows for full trust and nothing else, and never starts with Windows by itself", () => {
  const capabilities = [...manifest().matchAll(/<(?:\w+:)?Capability Name="([^"]+)"/g)].map((m) => m[1]);
  assert.deepEqual(capabilities, ["runFullTrust"]);
  assert.match(manifest(), /<desktop:StartupTask [^>]*Enabled="false"/);
});
