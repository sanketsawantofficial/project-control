// The three apps agree with each other. The PC app (Rust), the phone app (Kotlin) and the
// website (Astro) can't import each other, so the facts they share are checked here: the
// signing examples, the link's worked examples, the Midnight colours, the icons and key
// colours, and a licence row for every package.
import assert from "node:assert/strict";
import { createHmac } from "node:crypto";
import { existsSync, readdirSync } from "node:fs";
import { describe, test } from "node:test";
import { text as vectorsText, vectors } from "../scripts/link-vectors.mjs";
import { read, tableRows, tomlTables } from "./lib.mjs";

/** The signature the phone puts on a message's text: HMAC-SHA256, base64url unpadded. */
const sign = (secret, text) =>
  createHmac("sha256", Buffer.from(secret, "base64url")).update(text, "utf8").digest("base64url");

const CASES = JSON.parse(read("tests", "vectors", "signing.json")).cases;

describe("every signing example is what Node's own crypto makes", () => {
  CASES.forEach((c, i) => test(`case ${i}`, () => assert.equal(sign(c.secret, c.text), c.sig)));
});

test("the signing examples cover the hard cases", () => {
  const texts = CASES.map((c) => c.text);
  assert.ok(texts.includes(""));
  assert.ok(texts.some((t) => /[^\x00-\x7F]/.test(t)), "signed as UTF-8, not UTF-16");
  assert.ok(new Set(CASES.map((c) => c.secret)).size >= 3);
});

test("the link's worked examples are what the spec says (node scripts/link-vectors.mjs)", () => {
  assert.equal(read("tests", "vectors", "pairing.json"), vectorsText(), "run: npm run vectors");
  const codes = vectors().pairing.map((c) => c.code);
  assert.ok(codes.every((code) => /^\d{6}$/.test(code)));
  assert.equal(new Set(codes).size, codes.length);
});

// Colours

const hex2 = (n) => n.toString(16).toUpperCase().padStart(2, "0");

/** The Midnight colours as design.css has them: its first :root block. */
function midnight() {
  const css = read("site", "public", "design.css");
  const start = css.indexOf(":root");
  const block = css.slice(start, css.indexOf("}", start));
  const colours = {};
  for (const [, name, value] of block.matchAll(/--([\w-]+):\s*(#[0-9A-Fa-f]{6});/g)) colours[name] = value.toUpperCase();
  // A see-through colour: rgba(107, 78, 246, .18) is #6B4EF62E
  for (const [, name, r, g, b, a] of block.matchAll(/--([\w-]+):\s*rgba\((\d+),\s*(\d+),\s*(\d+),\s*([\d.]+)\);/g)) {
    // Python's round(): halves go to the even number, as the colours were first written
    const alpha = Number(a) * 255;
    const even = Math.abs(alpha - Math.trunc(alpha) - 0.5) < 1e-9 ? 2 * Math.round(alpha / 2) : Math.round(alpha);
    colours[name] = `#${[Number(r), Number(g), Number(b), even].map(hex2).join("")}`;
  }
  return colours;
}

/** Kotlin's surface1 and lineStrong are design.css's surface-1 and line-strong. */
const kebab = (name) => name.replace(/(?<=[a-z])(?=[0-9A-Z])/g, "-").toLowerCase();

const APPS = {
  pc: () =>
    Object.fromEntries(
      [...read("pc", "app", "ui", "theme.slint").matchAll(/property <color> ([\w-]+): (#[0-9A-Fa-f]{6}(?:[0-9A-Fa-f]{2})?);/g)].map(
        ([, name, value]) => [name, value.toUpperCase()],
      ),
    ),
  phone: () =>
    Object.fromEntries(
      [...read("phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui/Midnight.kt").matchAll(/val (\w+) = Color\(0xFF([0-9A-Fa-f]{6})\)/g)].map(
        ([, name, value]) => [kebab(name), `#${value.toUpperCase()}`],
      ),
    ),
  site: () =>
    Object.fromEntries(
      [...read("site", "src", "styles", "midnight.css").matchAll(/--([\w-]+):\s*(#[0-9A-Fa-f]{6});/g)].map(([, name, value]) => [name, value.toUpperCase()]),
    ),
};

describe("every app has design.css's Midnight colours", () => {
  for (const [app, colours] of Object.entries(APPS)) {
    test(app, () => {
      const found = colours();
      for (const name of ["bg", "text", "text-2", "accent"]) assert.ok(name in found, `${app} has no ${name}`);
      const theirs = midnight();
      for (const [name, value] of Object.entries(found)) {
        if (/-(top|bottom)$/.test(name) && !(name in theirs)) continue; // the two ends of a soft fall, set by the PC's looks
        assert.ok(name in theirs, `${name} is not a Midnight colour in design.css`);
        assert.equal(value, theirs[name], `${name} is ${value}, design.css says ${theirs[name]}`);
      }
    });
  }
});

test("the phone and the PC have the same icons and key colours", () => {
  const icons = (text) => [...text.matchAll(/"([A-Za-z]+)"(?:,| to) "([^"]+)"/g)].map((m) => [m[1], m[2]]);
  const kotlin = read("phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui/Icons.kt");
  const pc = icons(read("pc", "app", "src", "icons.rs"));
  assert.ok(pc.length > 0);
  assert.deepEqual(pc, icons(kotlin.split("fun iconPath")[0]));
  const rust = Object.fromEntries(
    [...read("pc", "app", "src", "words.rs").matchAll(/"(\w+)" => \(0x(\w\w), 0x(\w\w), 0x(\w\w)\)/g)].map(([, name, ...parts]) => [
      name,
      parts.map((p) => hex2(parseInt(p, 16))).join(""),
    ]),
  );
  const phone = Object.fromEntries([...kotlin.matchAll(/"(\w+)" -> Color\(0xFF(\w{6})\)/g)].map(([, name, value]) => [name, value]));
  assert.ok(Object.keys(rust).length > 0);
  assert.deepEqual(rust, phone);
});

// Licences

/** Every package the apps name: Rust crates, phone libraries, website packages. */
function packages() {
  const names = new Set();
  for (const crate of readdirSync(new URL("../pc", import.meta.url), { withFileTypes: true })) {
    if (!crate.isDirectory()) continue;
    let cargo;
    try {
      cargo = read("pc", crate.name, "Cargo.toml");
    } catch {
      continue;
    }
    for (const [table, keys] of Object.entries(tomlTables(cargo))) {
      // [dependencies], [dev-dependencies], [build-dependencies], and their Windows-only kind
      if (!/(^|\.)(dev-|build-)?dependencies$/.test(table)) continue;
      for (const { key } of keys) if (!key.startsWith("deck-")) names.add(key.split(".")[0]);
    }
  }
  for (const { line } of tomlTables(read("phone", "gradle", "libs.versions.toml")).libraries ?? []) {
    const module = line.match(/module\s*=\s*"([^"]+)"/);
    if (module) names.add(module[1]);
  }
  const site = JSON.parse(read("site", "package.json"));
  for (const name of [...Object.keys(site.dependencies ?? {}), ...Object.keys(site.devDependencies ?? {})]) names.add(name);
  return names;
}

test("every package of the apps has a licence row", () => {
  const checklist = read("docs", "legal-checklist.md");
  let section = checklist.slice(checklist.indexOf("## Third-party licences"));
  section = section.slice(0, section.indexOf("Not allowed without"));
  const rows = new Set(tableRows(section).map((row) => row[0]));
  const found = packages();
  for (const name of ["slint", "astro", "androidx.activity:activity-compose", "rfd"]) assert.ok(found.has(name), `didn't find ${name}`);
  for (const name of [...found].sort()) {
    assert.ok(rows.has(name), `${name} is used by an app but has no row in docs/legal-checklist.md. Check its licence, and what it brings with it, first.`);
  }
});

test("the phone's own look is the PC's Midnight", () => {
  const block = read("pc", "core", "src", "looks.rs").split('id: "midnight"')[1].split("Look {")[0];
  const rust = (name) => block.match(new RegExp(`\\b${name}: 0x([0-9A-F]{6}),`))?.[1];
  const kotlin = Object.fromEntries(
    [...read("phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui/PhoneLook.kt").matchAll(/val (\w+) = Color\(0xFF([0-9A-Fa-f]{6})\)/g)].map(
      ([, name, value]) => [name, value.toUpperCase()],
    ),
  );
  const names = { bg: "bg", surface1: "surface_1", surface2: "surface_2", surface3: "surface_3", line2: "line_2", text: "text", text2: "text_2", text3: "text_3" };
  for (const [kt, rs] of Object.entries(names)) assert.equal(kotlin[kt], rust(rs), `${kt}`);
});

test("the PC's pictures live in docs only: pc/app/shots stays empty (plan 8.19)", () => {
  const folder = new URL("../pc/app/shots/", import.meta.url);
  const pictures = existsSync(folder) ? readdirSync(folder).filter((name) => /\.(png|jpe?g)$/i.test(name)) : [];
  assert.deepEqual(pictures, [], "old pictures in pc/app/shots: npm run pc-shots writes to docs/design/pc");
  assert.match(read("pc", "app", "examples", "shots.rs"), /Say where the pictures go/, "the picture tool asks for its folder");
});

// The deck in a web browser (plan 9.19) signs in in the page's own script, with the
// browser's crypto: it must make the same proofs as the PC checks.
describe("the web deck page signs in as a phone does", () => {
  const page = read("pc", "link", "src", "web_deck.html");
  const script = page.slice(page.indexOf("function b64("), page.indexOf("function browserName("));
  const make = (fingerprint) =>
    new Function("fingerprint", "crypto", "btoa", "atob", `${script}; return proof;`)(fingerprint, globalThis.crypto, btoa, atob);
  vectors().signIn.forEach((c, i) =>
    test(`sign-in example ${i}`, async () => {
      assert.equal(await make(c.fingerprint)(c.secret, c.challenge), c.proof);
    }),
  );
  test("a press names the deck it's on, or the PC runs nothing", () => {
    const press = page.slice(page.indexOf("function press("), page.indexOf("function wire("));
    assert.match(press, /type: "press"[^}]*deck: deck\.id[^}]*key: key\.id/);
  });
  test("its key colours are the phone's", () => {
    const kotlin = read("phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui/Icons.kt");
    for (const [, name, hex] of page.match(/const COLORS = \{([^}]*)\}/)[1].matchAll(/(\w+): "#([0-9A-F]{6})"/g)) {
      assert.ok(kotlin.includes(`"${name}" -> Color(0xFF${hex})`), `${name} #${hex}`);
    }
  });
});

test("the PC, the phone and the website use the same festive dates", () => {
  // Plan 4.34: 1 December to 6 January, in pc/core/src/season.rs, the phone's Festive.kt
  // and the website's theme.js
  const rust = read("pc", "core", "src", "season.rs");
  const from = rust.match(/pub const FROM: \(u32, u32\) = \((\d+), (\d+)\);/).slice(1).map(Number);
  const to = rust.match(/pub const TO: \(u32, u32\) = \((\d+), (\d+)\);/).slice(1).map(Number);
  const kotlin = read("phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui/Festive.kt");
  assert.deepEqual(kotlin.match(/val FROM = (\d+) to (\d+)/).slice(1).map(Number), from);
  assert.deepEqual(kotlin.match(/val TO = (\d+) to (\d+)/).slice(1).map(Number), to);
  const site = read("site", "public", "theme.js");
  assert.ok(site.includes(`(month === ${from[0]} && day >= ${from[1]}) || (month === ${to[0]} && day <= ${to[1]})`), "theme.js has the same dates");
});

test("the PC and the phone agree on the watch's keys and the screens of Show on", () => {
  // The key menu's On the watch stops at the watch's size, and Show on's screens are the
  // ones the phone reads
  const rust = read("pc", "core", "src", "deck.rs");
  const kotlin = read("phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/watch/Watch.kt");
  assert.equal(Number(rust.match(/pub const WATCH_KEYS: usize = (\d+);/)[1]), Number(kotlin.match(/const val WATCH_KEYS = (\d+)/)[1]));
  const places = [...rust.match(/pub const PLACES: \[&str; \d+\] = \[([^\]]*)\]/)[1].matchAll(/"(\w+)"/g)].map((m) => m[1]);
  const dock = read("phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui/DeckDock.kt");
  for (const place of ["phone", "tablet"]) {
    assert.ok(places.includes(place) && dock.includes(`"${place}"`), place);
  }
  assert.ok(places.includes("watch") && kotlin.includes('showsOn("watch")'));
});
