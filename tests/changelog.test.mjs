// docs/changelog.md: the one list of what changed, for the website and each release
// (scripts/changelog.mjs). Its rules are at the top of the file.
import assert from "node:assert/strict";
import { test } from "node:test";
import { readFileSync } from "node:fs";
import { ROOT, product } from "../scripts/product.mjs";
import { compare } from "../scripts/semver.mjs";
import { entries, next, notes, problems, released } from "../scripts/changelog.mjs";

const text = readFileSync(`${ROOT}docs/changelog.md`, "utf8");

test("the changelog keeps its own rules", () => {
  assert.deepEqual(problems(text), []);
});

test("versions run newest first, each once, with a date that doesn't go forward", () => {
  const list = released(text);
  assert.ok(list.length >= 10);
  for (let i = 1; i < list.length; i += 1) {
    assert.ok(compare(list[i - 1].version, list[i].version) > 0, `${list[i - 1].version} before ${list[i].version}`);
    assert.ok(list[i - 1].date >= list[i].date, `${list[i - 1].version}'s date`);
  }
});

test("the app's version is in the changelog, or Unreleased is waiting to become it", () => {
  const here = product("VERSION");
  assert.ok(released(text).some((e) => e.version === here), `docs/changelog.md has no entry for ${here}`);
});

test("release notes and the next version come from the entries", () => {
  const sample = "## Unreleased\n\n### Fixed\n\n- A fix.\n\n## 1.0.0-beta.1 · 15 December 2026\n\n### New\n\n- A thing.\n\n### Fixed\n\n- Another.\n";
  assert.equal(notes("1.0.0-beta.1", sample), "### New\n\n- A thing.\n\n### Fixed\n\n- Another.\n");
  assert.equal(next("1.0.0-beta.1", sample), "1.0.0-beta.2");
  assert.equal(next("1.0.0", sample), "1.0.1");
  assert.equal(next("1.0.0", sample.replace("### Fixed\n\n- A fix.", "### New\n\n- New.")), "1.1.0");
  assert.equal(next("1.0.0", "## Unreleased\n\n"), null);
  assert.equal(entries(sample)[0].version, null);
});

test("points that read like code or plan numbers are caught", () => {
  const bad = "## Unreleased\n\n### Fixed\n\n- Fixed `deck.rs` (6.98).\n- **Mute** works.\n\n### New\n\n- Out of order.\n";
  const said = problems(bad);
  assert.ok(said.some((s) => /plan number/.test(s)));
  assert.ok(said.some((s) => /file name/.test(s)));
  assert.ok(said.some((s) => /bold or a link/.test(s)));
  assert.ok(said.some((s) => /New, Improved, Fixed/.test(s)));
});
