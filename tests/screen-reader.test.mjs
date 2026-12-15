// Narrator names every box and drop-down (plan 8.29): each TextField and Select in the PC
// window's .slint files has a label, placeholder or accessible-label, so a screen reader
// never says just "edit" or "combo box". The real window is walked page by page in
// pc/app/tests/screen_reader.rs; this catches a new one before anything is built.
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { ROOT, read } from "./lib.mjs";

const DIR = join("pc", "app", "ui");
const NAMED = /^\s*(label|placeholder|placeholder-text|accessible-label)\s*:/;

/** Each TextField or Select used in a .slint text, with its line and whether it is named. */
export function fields(text) {
  const lines = text.split("\n");
  const found = [];
  for (let at = 0; at < lines.length; at++) {
    const head = lines[at].match(/^\s*(?:[\w-]+ := )?(?:if .*: )?(TextField|Select) \{\s*$/);
    if (!head) continue;
    let depth = 1;
    let named = false;
    for (let end = at + 1; end < lines.length && depth > 0; end++) {
      // Only the field's own lines, not those of something nested inside it
      if (depth === 1 && NAMED.test(lines[end])) named = true;
      depth += (lines[end].match(/\{/g) ?? []).length - (lines[end].match(/\}/g) ?? []).length;
    }
    found.push({ kind: head[1], line: at + 1, named });
  }
  return found;
}

test("a field counts as named only by its own label, placeholder or accessible-label", () => {
  const text = [
    "Select {",
    "    model: [];",
    "}",
    "name := TextField {",
    "    label: \"Name\";",
    "}",
    "if a: Select {",
    "    Rectangle {",
    "        accessible-label: \"inner\";",
    "    }",
    "}",
  ].join("\n");
  assert.deepEqual(fields(text), [
    { kind: "Select", line: 1, named: false },
    { kind: "TextField", line: 4, named: true },
    { kind: "Select", line: 7, named: false },
  ]);
});

test("every box and drop-down in the PC window has a name a screen reader reads", () => {
  const files = readdirSync(join(ROOT, DIR)).filter((name) => name.endsWith(".slint"));
  assert.ok(files.length > 5, "the window has its .slint files");
  const all = files.flatMap((file) => fields(read(join(DIR, file))).map((field) => ({ file, ...field })));
  assert.ok(all.length > 20, "the window has boxes and drop-downs");
  const nameless = all.filter((field) => !field.named).map((field) => `${field.file}:${field.line} ${field.kind}`);
  assert.deepEqual(nameless, [], "give each a label: the words of the row it sits in");
});
