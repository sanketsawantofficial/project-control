// Version numbers (docs/versions.md) and the check that every update to main raises the
// version and has its own entry in docs/changelog.md (scripts/version-check.mjs).
import assert from "node:assert/strict";
import { test } from "node:test";
import { product } from "../scripts/product.mjs";
import { check, compare, fileVersion, parse, versionIn } from "../scripts/version-check.mjs";

const quiet = () => {};
const changelog = (version) => `# What's new\n\n## ${version} · 14 December 2026\n\n### Fixed\n\n- A fix.\n`;

test("a higher version with a changelog entry passes; the same one fails", () => {
  const here = product("VERSION");
  assert.equal(check("0.0.1", here, quiet, changelog(here)), 0);
  let said = "";
  assert.equal(check(here, here, (words) => (said = words), changelog(here)), 1);
  assert.match(said, /Raise it/);
});

test("a new version needs its own entry in the changelog", () => {
  let said = "";
  assert.equal(check("0.76.0", "1.0.0-beta.1", (words) => (said = words), changelog("0.76.0")), 1);
  assert.match(said, /no entry for 1\.0\.0-beta\.1/);
  assert.equal(check("0.76.0", "1.0.0-beta.1", quiet, changelog("1.0.0-beta.1")), 0);
});

test("versions compare as Semantic Versioning has them", () => {
  assert.ok(compare("0.1.10", "0.1.9") > 0);
  assert.ok(compare("1.0.0", "0.99.99") > 0);
  assert.ok(compare("1.0.0-beta.1", "0.76.0") > 0);
  assert.ok(compare("1.0.0-beta.10", "1.0.0-beta.9") > 0);
  assert.ok(compare("1.0.0-rc.1", "1.0.0-beta.9") > 0);
  assert.ok(compare("1.0.0", "1.0.0-rc.3") > 0);
  assert.ok(compare("1.0.1", "1.0.0") > 0);
  assert.equal(compare("1.0.0-beta.2", "1.0.0-beta.2"), 0);
  for (const bad of ["1.2", "1.0.0-beta", "1.0.0-Beta.1", "1.0.0-preview.1", "v1.0.0", "1.0.0-beta.0"]) assert.throws(() => parse(bad), bad);
});

test("Windows' four numbers rise with the version", () => {
  assert.equal(fileVersion("1.0.0-beta.1"), "1.0.0.101");
  assert.equal(fileVersion("1.0.0-rc.2"), "1.0.0.202");
  assert.equal(fileVersion("1.0.0"), "1.0.0.1000");
  const order = ["0.76.0", "1.0.0-alpha.1", "1.0.0-beta.1", "1.0.0-beta.2", "1.0.0-rc.1", "1.0.0", "1.0.1", "1.1.0"];
  const packed = order.map((v) => fileVersion(v).split(".").reduce((sum, n) => sum * 65536 + Number(n), 0));
  assert.deepEqual([...packed].sort((a, b) => a - b), packed);
});

test("main's version is read from product.toml, or the first app's file", () => {
  assert.equal(versionIn('APP_NAME = "x"\nVERSION = "0.9.1"\n'), "0.9.1");
  assert.equal(versionIn('APP_NAME = "x"\nVERSION = "1.0.0-beta.1"\n'), "1.0.0-beta.1");
  assert.equal(versionIn('__version__ = "0.2.0"\n'), "0.2.0");
});
