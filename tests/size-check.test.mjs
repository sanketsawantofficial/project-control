import { test } from "node:test";
import assert from "node:assert/strict";
import { kindOf, sizes, tooBig } from "../scripts/size-check.mjs";

test("a download that grows more than 10% fails the build (plan 8.13)", () => {
  assert.equal(kindOf("krez-control-android-0.74.0.apk"), "android");
  assert.equal(kindOf("krez-control-setup-0.74.0.exe"), "setup");
  assert.equal(kindOf("krez-control-watch-0.74.0.apk"), "watch");
  assert.equal(kindOf("build-info.json"), null);
  const before = sizes([{ name: "x-android-0.73.0.apk", size: 2_000_000 }, { name: "x-setup-0.73.0.exe", size: 10_000_000 }]);
  assert.deepEqual(tooBig({ android: 2_150_000, setup: 10_000_000 }, before), []);
  assert.equal(tooBig({ android: 2_300_000 }, before).length, 1);
  assert.deepEqual(tooBig({ android: 9_000_000 }, {}), [], "a first build only prints");
});
