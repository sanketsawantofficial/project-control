import { test } from "node:test";
import assert from "node:assert/strict";
import { PARTS, partsFor } from "../scripts/check-all.mjs";

test("a change picks the parts it needs, and the repo's own checks always run", () => {
  assert.deepEqual(partsFor([]), ["repo"]);
  assert.deepEqual(partsFor(["pc/app/ui/deck.slint"]), ["repo", "pc"]);
  assert.deepEqual(partsFor(["phone/shared/src/x.kt"]), ["repo", "phone"]);
  assert.deepEqual(partsFor(["docs/plan.md"]), ["repo", "site"]);
  assert.deepEqual(partsFor(["product.toml"]), ["repo", "pc", "phone", "site"]);
});

test("every part has at least one step", () => {
  for (const [name, part] of Object.entries(PARTS)) assert.ok(part.steps.length > 0, name);
});

import { goodBranch } from "../scripts/ship.mjs";

test("ship takes only branch names the rules allow", () => {
  for (const ok of ["feature/one-plan", "module/deck-bands", "theme/amoled-black"]) assert.ok(goodBranch(ok), ok);
  for (const bad of ["main", "develop", "claude/great-cerf", "feature/Big", "feature/", "fix/x"]) assert.ok(!goodBranch(bad), bad);
});
