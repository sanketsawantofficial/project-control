// Short functions in the window's code (plan 6.101): no function in pc/app/src/ui is over
// 150 lines, so each part of a page can be read, and changed, on its own.
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { ROOT, read } from "./lib.mjs";

const LIMIT = 150;
const DIR = join("pc", "app", "src", "ui");

/** Each function in a Rust file with its line count: from its `fn` line to the closing
 * brace at the same indent (rustfmt's layout). */
export function functions(text) {
  const lines = text.split("\n");
  const found = [];
  for (let at = 0; at < lines.length; at++) {
    const head = lines[at].match(/^(\s*)(?:pub(?:\([a-z]+\))? )?fn (\w+)/);
    if (!head || lines[at].trimEnd().endsWith(";")) continue;
    const close = head[1] + "}";
    let end = at;
    while (end < lines.length && lines[end] !== close) end++;
    found.push({ name: head[2], lines: end - at + 1 });
    at = end;
  }
  return found;
}

test("the line counter counts a function from its fn line to its closing brace", () => {
  const text = "fn one() {\n    a();\n}\n\npub(super) fn two(x: i32) {\n    if x > 0 {\n        b();\n    }\n}\n";
  assert.deepEqual(functions(text), [
    { name: "one", lines: 3 },
    { name: "two", lines: 5 },
  ]);
});

test(`no function in the window's code is over ${LIMIT} lines`, () => {
  const files = readdirSync(join(ROOT, DIR)).filter((name) => name.endsWith(".rs"));
  assert.ok(files.length > 3, "the window's code has its files");
  const long = files.flatMap((file) =>
    functions(read(DIR, file))
      .filter((fn) => fn.lines > LIMIT)
      .map((fn) => `${file}: ${fn.name} is ${fn.lines} lines`),
  );
  assert.deepEqual(long, [], "split these into shorter functions");
});
