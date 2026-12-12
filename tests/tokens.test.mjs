// One design system for all three (plan 4.11): docs/design/tokens.json is the one list of
// spacing, corners, type sizes and motion, and the PC app, the phone app and the website
// must carry exactly those values. Words are sized only from the type scale.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { ROOT, read } from "./lib.mjs";

const TOKENS = JSON.parse(read("docs", "design", "tokens.json"));
const THEME = read("pc", "app", "ui", "theme.slint");
const PHONE = read("phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui/Tokens.kt");
const SITE = read("site", "public", "design.css");
const camel = (name) => name.replace(/-(\w)/g, (_, c) => c.toUpperCase());

/** The number a pattern finds in a file, or a failure naming what is missing. */
function value(text, pattern, what) {
  const found = text.match(pattern);
  assert.ok(found, `${what} is missing`);
  return Number(found[1]);
}

test("the PC, the phone and the website share the spacing steps", () => {
  for (const [step, size] of Object.entries(TOKENS.space)) {
    assert.equal(value(THEME, new RegExp(`property <length> space-${step}: (\\d+)px;`), `PC space-${step}`), size);
    assert.equal(value(PHONE, new RegExp(`val x${step} = (\\d+)\\.dp`), `phone Space.x${step}`), size);
    assert.equal(value(SITE, new RegExp(`--space-${step}: (\\d+)px;`), `site --space-${step}`), size);
  }
});

test("the three share the corner sizes", () => {
  for (const [name, size] of Object.entries(TOKENS.radius)) {
    assert.equal(value(THEME, new RegExp(`property <length> radius-${name}: (\\d+)px;`), `PC radius-${name}`), size);
    assert.equal(value(PHONE, new RegExp(`object Radius \\{[^}]*val ${name} = (\\d+)\\.dp`), `phone Radius.${name}`), size);
    assert.equal(value(SITE, new RegExp(`--radius-${name}: (\\d+)px;`), `site --radius-${name}`), size);
  }
});

test("the three share the type scale", () => {
  for (const [name, size] of Object.entries(TOKENS.type)) {
    assert.equal(value(THEME, new RegExp(`property <length> type-${name}: (\\d+)px \\* text-scale;`), `PC type-${name}`), size);
    assert.equal(value(PHONE, new RegExp(`object Type \\{[^}]*val ${camel(name)} = (\\d+)\\.sp`), `phone Type.${camel(name)}`), size);
    assert.equal(value(SITE, new RegExp(`--type-${name}: (\\d+)px;`), `site --type-${name}`), size);
  }
});

test("the three share the motion", () => {
  assert.equal(value(THEME, /quick: still \|\| light \? 0ms : (\d+)ms;/, "PC quick"), TOKENS.motion.quick);
  assert.equal(value(THEME, /calm: still \|\| light \? 0ms : (\d+)ms;/, "PC calm"), TOKENS.motion.calm);
  assert.equal(value(PHONE, /QUICK = (\d+)/, "phone Motion.QUICK"), TOKENS.motion.quick);
  assert.equal(value(PHONE, /CALM = (\d+)/, "phone Motion.CALM"), TOKENS.motion.calm);
  assert.equal(value(SITE, /--speed: \.(\d+)s;/, "site --speed") * 10, TOKENS.motion.quick);
  assert.equal(value(SITE, /--calm: \.(\d+)s;/, "site --calm") * 100, TOKENS.motion.calm);
});

// Numbers bigger than the scale (a countdown, a level, a tally) may set their own size
const BIG = TOKENS.type.display;

test("the PC window sizes its words from the type scale", () => {
  const folder = join(ROOT, "pc", "app", "ui");
  const raw = [];
  for (const file of readdirSync(folder).filter((f) => f.endsWith(".slint") && f !== "theme.slint")) {
    for (const [line, size] of read("pc", "app", "ui", file).matchAll(/font-size: ([0-9.]+)px[^;]*;/g)) {
      // The over-game mini deck (float.slint) and the A to A of Text size keep fixed sizes
      if (Number(size) < BIG && file !== "float.slint" && !/^font-size: (12|20)px;$/.test(line)) raw.push(`${file}: ${line}`);
    }
  }
  assert.deepEqual(raw, [], "use a Theme.type-… size");
});

test("the phone sizes its words from the type scale", () => {
  const folder = join(ROOT, "phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui");
  const raw = [];
  for (const file of readdirSync(folder).filter((f) => f.endsWith(".kt") && f !== "Tokens.kt")) {
    const text = read("phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui", file);
    for (const [line, size] of text.matchAll(/fontSize = (?:if \([^)]*\) )?(\d+)\.sp/g)) if (Number(size) < BIG) raw.push(`${file}: ${line}`);
  }
  assert.deepEqual(raw, [], "use a Type.… size");
});

// Text roles (plan 2.6): each kind of words is defined once, on each platform, as the list says.
test("the PC and the phone define the text roles as the token list says", () => {
  const parts = read("pc", "app", "ui", "parts.slint");
  for (const [name, [size, weight, colour]] of Object.entries(TOKENS.text.pc)) {
    const body = parts.match(new RegExp(`export component ${name} inherits Text \\{([^}]*)\\}`));
    assert.ok(body, `PC text role ${name} is missing from parts.slint`);
    assert.match(body[1], new RegExp(`font-size: Theme\\.type-${size};`), `PC ${name} size`);
    assert.match(body[1], new RegExp(`color: Theme\\.${colour};`), `PC ${name} colour`);
    if (weight === 400) assert.doesNotMatch(body[1], /font-weight/, `PC ${name} weight`);
    else assert.match(body[1], new RegExp(`font-weight: ${weight};`), `PC ${name} weight`);
  }
  const roles = read("phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui/TextRole.kt");
  const kotlinColour = { text: "text", "text-2": "text2", "text-3": "text3" };
  for (const [name, [size, weight, colour]] of Object.entries(TOKENS.text.phone)) {
    const line = roles.match(new RegExp(`val ${name} get\\(\\) = TextStyle\\(([^)]*)\\)`));
    assert.ok(line, `phone TextRole.${name} is missing`);
    assert.match(line[1], new RegExp(`color = Midnight\\.${kotlinColour[colour]}\\b`), `phone ${name} colour`);
    assert.match(line[1], new RegExp(`fontSize = Type\\.${camel(size)}\\b`), `phone ${name} size`);
    assert.equal(/FontWeight\.SemiBold/.test(line[1]), weight === 600, `phone ${name} weight`);
  }
});

test("no PC screen spells out a text role by hand", () => {
  const dir = join(ROOT, "pc", "app", "ui");
  const roles = Object.entries(TOKENS.text.pc);
  for (const file of readdirSync(dir).filter((f) => f.endsWith(".slint") && f !== "theme.slint")) {
    const text = read("pc", "app", "ui", file);
    for (const [, body] of text.matchAll(/(?:^|[^\w-])(?<!inherits )Text \{([^{}]*)\}/g)) {
      const get = (p) => body.match(new RegExp(`\\n\\s*${p}: ([^;\\n]+);`))?.[1].trim();
      const size = get("font-size"), colour = get("color"), weight = Number(get("font-weight") ?? 400);
      for (const [name, [s, w, c]] of roles) {
        assert.ok(!(size === `Theme.type-${s}` && colour === `Theme.${c}` && weight === w), `${file}: a Text with ${name}'s size, weight and colour: use ${name}`);
      }
    }
  }
});

test("the PC draws corners from the theme, and Settings types no colours (plan 2.6)", () => {
  const ui = join(ROOT, "pc", "app", "ui");
  for (const file of readdirSync(ui).filter((f) => f.endsWith(".slint"))) {
    const text = readFileSync(join(ui, file), "utf8");
    const raw = text.match(/border-radius: \d+(\.\d+)?px;/g) ?? [];
    assert.deepEqual(raw, [], `${file}: corners come from Theme.radius-*, or half the size for round ends`);
  }
  const settings = readFileSync(join(ui, "settings.slint"), "utf8");
  assert.deepEqual(settings.match(/#[0-9a-fA-F]{6}/g) ?? [], [], "settings.slint: colours come from Theme");
});

// Spacing by role (plan 4.17): every padding and gap comes from the theme, so the same kind
// of box has the same room everywhere. 0 and a 1 px hairline may stay; so may the few
// offsets that line words up under an icon (36, 64) or under the window's bar (104).
const LAYOUT_OFFSETS = new Set([36, 64, 104]);

test("the PC window's padding and gaps come from the theme", () => {
  const folder = join(ROOT, "pc", "app", "ui");
  const raw = [];
  for (const file of readdirSync(folder).filter((f) => f.endsWith(".slint") && f !== "theme.slint" && f !== "float.slint")) {
    for (const [line, value] of read("pc", "app", "ui", file).matchAll(/^\s*(?:padding(?:-left|-right|-top|-bottom)?|spacing)\s*:([^;\n]*);/gm)) {
      for (const [, n] of value.matchAll(/(?<![\w.-])(\d+)px\b/g)) {
        if (Number(n) > 1 && !LAYOUT_OFFSETS.has(Number(n))) raw.push(`${file}: ${line.trim()}`);
      }
    }
  }
  assert.deepEqual(raw, [], "use Theme.space-… or a role (Theme.pad-card, Theme.gap-row, …)");
});

test("the phone's padding and gaps come from Space", () => {
  const folder = join(ROOT, "phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui");
  const raw = [];
  for (const file of readdirSync(folder).filter((f) => f.endsWith(".kt") && f !== "Tokens.kt")) {
    const text = read("phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui", file);
    for (const [call, args] of text.matchAll(/\b(?:padding|spacedBy)\(([^()]*)\)/g)) {
      for (const [, n] of args.matchAll(/(?<![\w.])(\d+)\.dp\b/g)) if (Number(n) > 1) raw.push(`${file}: ${call}`);
    }
  }
  assert.deepEqual(raw, [], "use Space.x…");
});
