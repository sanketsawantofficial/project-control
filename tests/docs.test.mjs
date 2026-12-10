// Checks that keep the plan documents honest with each other: links that lead nowhere,
// sums that don't add up, words we promised not to use, and the product name typed in code.
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { describe, test } from "node:test";
import { product } from "../scripts/product.mjs";
import { DOCS, ROOT, ours, read, rel, tableRows } from "./lib.mjs";

// The website's own pages link as built pages (docs/x.html), not as files here
const SITE_PAGES = new Set([join(ROOT, "site", "src", "docs"), join(ROOT, "site", "src", "legal")]);
const MARKDOWN = ours("*.md").filter((path) => !SITE_PAGES.has(dirname(path)));

/** The file's text without fenced code blocks. */
const prose = (path) => readFileSync(path, "utf8").replace(/```[\s\S]*?```/g, "");

/** The link anchor GitHub gives a heading. */
const anchor = (heading) =>
  heading
    .trim()
    .toLowerCase()
    .replace(/[^\p{L}\p{N}_\s-]/gu, "")
    .replace(/\s/g, "-");

/** A CSV line's cells, with "quoted, cells". */
function cells(line) {
  const out = [];
  let cell = "";
  let quoted = false;
  for (let i = 0; i < line.length; i += 1) {
    const c = line[i];
    if (quoted) {
      if (c === '"' && line[i + 1] === '"') {
        cell += '"';
        i += 1;
      } else if (c === '"') quoted = false;
      else cell += c;
    } else if (c === '"') quoted = true;
    else if (c === ",") {
      out.push(cell);
      cell = "";
    } else cell += c;
  }
  out.push(cell);
  return out;
}

function timeline() {
  const [header, ...lines] = read("docs", "timeline.csv").trim().split(/\r?\n/);
  const names = cells(header);
  const rows = lines.map((line) => Object.fromEntries(cells(line).map((value, i) => [names[i], value])));
  return { stages: rows.slice(0, -1), total: rows.at(-1) };
}

describe("links lead somewhere", () => {
  for (const path of MARKDOWN) {
    test(rel(path), () => {
      for (const [, target] of prose(path).matchAll(/\[[^\]]*\]\(([^)\s]+)\)/g)) {
        if (/^(https?:|mailto:)/.test(target)) continue;
        const [file, hash] = target.split("#");
        const linked = file ? resolve(dirname(path), file) : path;
        assert.ok(existsSync(linked), `${rel(path)} links to ${target}, which doesn't exist`);
        if (hash && linked.endsWith(".md")) {
          const anchors = new Set([...prose(linked).matchAll(/^#+\s+(.*)$/gm)].map((m) => anchor(m[1])));
          assert.ok(anchors.has(hash), `${rel(path)} links to a missing heading: ${target}`);
        }
      }
    });
  }
});

test("every screenshot in docs/design is listed", () => {
  const listing = read("docs", "design", "README.md");
  for (const image of ours("*.png").filter((path) => dirname(path) === join(DOCS, "design"))) {
    assert.ok(listing.includes(image.split("/").at(-1)), `${rel(image)} is missing from docs/design/README.md`);
  }
});

describe("the timeline", () => {
  test("adds up", () => {
    const { stages, total } = timeline();
    assert.equal(total.Stage, "Total");
    let doneBy = 0;
    for (const stage of stages) {
      const [low, likely, high] = ["Min days", "Likely days", "Max days"].map((c) => Number(stage[c]));
      assert.ok(low <= likely && likely <= high, `${stage.Stage}: min, likely and max are out of order`);
      doneBy += likely;
      assert.equal(Number(stage["Done by day"]), doneBy, `${stage.Stage}: wrong running total`);
    }
    for (const column of ["Likely days", "Min days", "Max days"]) {
      const sum = stages.reduce((all, stage) => all + Number(stage[column]), 0);
      assert.equal(Number(total[column]), sum, `Total of ${column}`);
    }
  });

  test("the roadmap's table matches it", () => {
    const { stages } = timeline();
    const roadmap = Object.fromEntries(
      tableRows(read("docs", "roadmap.md"))
        .filter((row) => /^\d+\. /.test(row[0]))
        .map((row) => [row[0], [Number(row[2]), Number(row[3].match(/\d+/)[0])]]),
    );
    const planned = Object.fromEntries(
      stages.map((s) => [s.Stage, [Number(s["Likely days"]), Number(s["Done by day"])]]),
    );
    assert.deepEqual(roadmap, planned);
  });

  test("the roadmap's headline matches it", () => {
    const { total } = timeline();
    const headline = read("docs", "roadmap.md").match(/\*\*(\d+) working days.*?\((\d+)–(\d+)\)/);
    assert.ok(headline, "roadmap.md no longer states the total and its range");
    assert.deepEqual(headline.slice(1), [total["Likely days"], total["Min days"], total["Max days"]]);
  });
});

describe("words we don't use (docs/brand.md)", () => {
  for (const path of MARKDOWN) {
    test(rel(path), () => {
      readFileSync(path, "utf8")
        .split("\n")
        .forEach((line, i) => {
          const where = `${rel(path)}:${i + 1}`;
          if (/stream[ -]deck/i.test(line)) {
            assert.match(line, /Elgato|Corsair/, `${where} says "stream deck" without naming Elgato or Corsair. Our product is a "stream controller".`);
          }
          if (/co-?pilot/i.test(line)) {
            assert.match(line, /Microsoft/, `${where} calls something a "co-pilot". Say "safety net".`);
          }
        });
    });
  }
});

// Every app's code: Rust and Slint, Kotlin and its Android files, TypeScript and Astro,
// and the repo's own scripts and checks
const CODE = ["*.rs", "*.slint", "*.kt", "*.kts", "*.xml", "*.astro", "*.ts", "*.mjs", "*.js", "*.html", "*.css", "*.py"];

test("the product name is written in one place only (renaming stays a one-line change)", () => {
  const name = product("APP_NAME");
  const code = CODE.flatMap((pattern) => ours(pattern));
  assert.ok(code.length > 100, "found no code to check");
  for (const path of code) {
    assert.ok(!readFileSync(path, "utf8").includes(name), `${rel(path)} spells out the product name. Read APP_NAME from product.toml instead.`);
  }
});
