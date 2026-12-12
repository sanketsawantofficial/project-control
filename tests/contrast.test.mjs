// The contrast test (build guide, section 10): the PC's and the phone's Midnight colours.
// Words need 4.5 to 1 against every surface they sit on; icons, edges and status fills
// need 3 to 1. The other looks, accents and contrast levels are checked in Rust
// (pc/app/tests/looks.rs); this reads the colour files the apps are built from, so a
// colour changed by hand in either app is caught too.
import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { read } from "./lib.mjs";

function luminance(rgb) {
  const channel = (c) => {
    const v = c / 255;
    return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  };
  const [r, g, b] = [0, 2, 4].map((i) => parseInt(rgb.slice(i, i + 2), 16));
  return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b);
}

export function contrast(a, b) {
  const [high, low] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (high + 0.05) / (low + 0.05);
}

// A colour with see-through (8 digits) is a tint, never a surface or words: left out
const PC = Object.fromEntries(
  [...read("pc", "app", "ui", "theme.slint").matchAll(/property <color> ([\w-]+): #([0-9A-Fa-f]{6})([0-9A-Fa-f]{2})?;/g)]
    .filter(([, , , alpha]) => !alpha)
    .map(([, name, value]) => [name, value.toUpperCase()]),
);
const PHONE = Object.fromEntries(
  [...read("phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui/Midnight.kt").matchAll(/val (\w+) = Color\(0xFF([0-9A-Fa-f]{6})\)/g)].map(
    ([, name, value]) => [name, value.toUpperCase()],
  ),
);

const PC_SURFACES = ["bg", "surface-1", "surface-2", "surface-3", "sunken", "card-top", "card-bottom", "card-raised-top", "card-raised-bottom",
  "sidebar-top", "sidebar-bottom", "button-top", "button-bottom", "nav-on-top", "nav-on-bottom"];
const PC_WORDS = ["text", "text-2", "text-3", "link", "live-text", "ok-text", "warn-text", "safety"];
const PC_MARKS = ["live", "ok", "warn", "focus", "accent-hi"];
// A switch's outline and a drop box's edge sit on these
const PC_EDGE_SURFACES = ["bg", "surface-1", "surface-2", "card-top", "card-bottom", "card-raised-top"];
const PHONE_SURFACES = ["bg", "surface1", "surface2", "surface3"];
const PHONE_WORDS = ["text", "text2", "text3", "link", "liveText", "okText"];
const PHONE_MARKS = ["live", "ok"];

/** Every pair reaches the ratio; the message names the one that doesn't. */
function reaches(colours, fronts, backs, ratio) {
  for (const front of fronts) {
    for (const back of backs) {
      assert.ok(front in colours && back in colours, `no colour ${front in colours ? back : front}`);
      const got = contrast(colours[front], colours[back]);
      assert.ok(got >= ratio, `${front} on ${back}: ${got.toFixed(2)} to 1, needs ${ratio}`);
    }
  }
}

test("the colour files were read", () => {
  assert.ok(Object.keys(PC).length > 30);
  for (const name of ["bg", "text", "accent"]) assert.ok(name in PHONE);
});

describe("the PC", () => {
  test("words read on every surface", () => reaches(PC, PC_WORDS, PC_SURFACES, 4.5));
  test("icons and edges show on every surface", () => reaches(PC, PC_MARKS, PC_SURFACES, 3));
  test("strong edges show on cards", () => reaches(PC, ["line-strong"], PC_EDGE_SURFACES, 3));
  // Marks and words on a solid accent: near-black on the fresh orange (plan 6.72)
  test("words read on the accent", () => reaches(PC, ["on-accent"], ["accent", "accent-hi", "accent-lo"], 4.5));
  test("words read on the main buttons", () =>
    reaches(PC, ["on-primary"], ["primary-top", "primary-bottom", "primary-hover-top", "primary-hover-bottom"], 4.5));
});

describe("the phone", () => {
  test("words read on every surface", () => reaches(PHONE, PHONE_WORDS, PHONE_SURFACES, 4.5));
  test("status colours show on every surface", () => reaches(PHONE, PHONE_MARKS, PHONE_SURFACES, 3));
  // Midnight.onAccent: near-black on a bright accent like the fresh orange (plan 6.72)
  test("words read on the accent", () => reaches({ ...PHONE, onAccent: "17110A" }, ["onAccent"], ["accent"], 4.5));
});

test("the phone and the PC use the same Midnight", () => {
  const same = { bg: "bg", surface1: "surface-1", surface2: "surface-2", surface3: "surface-3", line2: "line-2", live: "live", liveText: "live-text",
    ok: "ok", okText: "ok-text", text: "text", text2: "text-2", text3: "text-3", accent: "accent", link: "link" };
  for (const [phone, pc] of Object.entries(same)) assert.equal(PHONE[phone], PC[pc], `phone ${phone} ${PHONE[phone]}, PC ${pc} ${PC[pc]}`);
});

// Body text aims higher (plan 4.11): the main and second words reach WCAG AAA, 7 to 1,
// on the surfaces body text sits on; hints and status words keep AA above
test("body words reach AAA on the PC and the phone", () => {
  reaches(PC, ["text", "text-2"], ["bg", "surface-1", "surface-2", "card-top", "card-bottom"], 7);
  reaches(PHONE, ["text", "text2"], ["bg", "surface1", "surface2"], 7);
});
