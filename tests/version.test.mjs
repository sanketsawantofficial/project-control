// Every update to main raises the version (scripts/version-check.mjs).
import assert from "node:assert/strict";
import { test } from "node:test";
import { product } from "../scripts/product.mjs";
import { check, compare, parse, versionIn } from "../scripts/version-check.mjs";

const quiet = () => {};

test("a higher version passes and the same one fails", () => {
  const here = product("VERSION");
  const [major, minor, patch] = parse(here);
  assert.equal(check(`${major}.${minor}.${Math.max(0, patch - 1)}`, here, quiet), patch ? 0 : 1);
  let said = "";
  assert.equal(check(here, here, (words) => (said = words)), 1);
  assert.match(said, /Raise it/);
  assert.equal(check("0.0.0", here, quiet), 0);
});

test("versions compare as numbers, not text", () => {
  assert.ok(compare("0.1.10", "0.1.9") > 0);
  assert.ok(compare("1.0.0", "0.99.99") > 0);
  assert.throws(() => parse("1.2"));
});

test("main's version is read from product.toml, or the first app's file", () => {
  assert.equal(versionIn('APP_NAME = "x"\nVERSION = "0.9.1"\n'), "0.9.1");
  assert.equal(versionIn('__version__ = "0.2.0"\n'), "0.2.0");
});
