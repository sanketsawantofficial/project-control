// Writes the final design's tokens (docs/design/tokens.json) into the files the three apps
// are built from, so a colour or size is typed once (final design hand-off, 19 December
// 2026, build step 1). `node scripts/tokens.mjs` writes; `--check` only says whether any
// file is out of step (tests/tokens.test.mjs runs the same check).
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(fileURLToPath(import.meta.url), "..", "..");
const PATHS = {
  theme: "pc/app/ui/theme.slint",
  phoneLook: "phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui/PhoneLook.kt",
  midnight: "phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui/Midnight.kt",
  phoneTokens: "phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui/Tokens.kt",
  site: "site/public/design.css",
  siteMidnight: "site/src/styles/midnight.css",
};

export const TOKENS = JSON.parse(readFileSync(join(ROOT, "docs", "design", "tokens.json"), "utf8"));
const C = TOKENS.color;

/** Which token each colour in each file takes. */
export const COLOURS = {
  // PC window: Theme's starting values are Midnight's (Settings › Look paints the others)
  theme: {
    bg: C.page, "surface-1": C["surface-1"], "surface-2": C["surface-2"], "surface-3": C["surface-3"], sunken: C.sidebar,
    line: C.line, "line-2": C.edge, text: C.text, "text-2": C["text-2"], "text-3": C["text-3"],
    accent: C.accent, "on-accent": C["on-accent"], "on-primary": C["on-accent"], link: C.link, focus: C.link,
    live: C.live, ok: C.confirmed, warn: C["needs-you"], panic: C.panic, "sidebar-edge": C.edge,
    "glow-top": C.page, "card-top": C["surface-1"], "card-bottom": C["surface-1"],
    "card-raised-top": C["surface-2"], "card-raised-bottom": C["surface-2"],
    "button-top": C["surface-2"], "button-bottom": C["surface-2"],
    "button-hover-top": C["surface-3"], "button-hover-bottom": C["surface-3"],
    "primary-top": C.accent, "primary-bottom": C.accent,
    "sidebar-top": C.sidebar, "sidebar-bottom": C.sidebar, "nav-on-top": C["surface-3"], "nav-on-bottom": C["surface-3"],
  },
  // The phone's own look before a PC shares one
  phoneLook: {
    bg: C.page, surface1: C["surface-1"], surface2: C["surface-2"], surface3: C["surface-3"], line2: C.edge,
    text: C.text, text2: C["text-2"], text3: C["text-3"],
  },
  midnight: {
    bg: C.page, surface1: C["surface-1"], surface2: C["surface-2"], surface3: C["surface-3"], line2: C.edge,
    text: C.text, text2: C["text-2"], text3: C["text-3"], accent: C.accent, link: C.link, panic: C.panic,
  },
  siteMidnight: {
    bg: C.page, "surface-1": C["surface-1"], "line-2": C.edge, text: C.text, "text-2": C["text-2"], accent: C.accent, link: C.link,
  },
  site: {
    bg: C.page, "bg-2": C.sidebar, sunken: C.sidebar, "glow-top": C.page,
    "surface-1": C["surface-1"], "surface-2": C["surface-2"], "surface-3": C["surface-3"],
    "key-top": C["surface-2"], "key-bottom": C["surface-2"], line: C.line, "line-2": C.edge,
    text: C.text, "text-2": C["text-2"], "text-3": C["text-3"], accent: C.accent,
    "on-primary": C["on-accent"], "accent-text": C["on-accent"], "on-accent": C["on-accent"],
    live: C.live, ok: C.confirmed, danger: C.live, "danger-fill": C.panic, panic: C.panic, warn: C["needs-you"],
    link: C.link, focus: C.link, "on-pic": C.text, selected: C["surface-3"], "inverse-bg": C.text, "inverse-text": C.page,
  },
};

const hex = (value) => value.replace("#", "").toUpperCase();

function setColours(file, text) {
  for (const [name, value] of Object.entries(COLOURS[file])) {
    let pattern, replace;
    if (file === "theme") {
      pattern = new RegExp(`(property <color> ${name}: )#[0-9A-Fa-f]{6};`);
      replace = `$1${value.toUpperCase()};`;
    } else if (file === "site" || file === "siteMidnight") {
      pattern = new RegExp(`(\\n\\s*--${name}: )[^;]*;`);
      replace = `$1${value.toUpperCase()};`;
    } else {
      // Kotlin: the first `val name = Color(0xFF......)` (Midnight's own block or MidnightBase)
      pattern = file === "midnight"
        ? new RegExp(`(object MidnightBase \\{[^}]*?val ${name} = Color\\(0xFF)[0-9A-Fa-f]{6}\\)`)
        : new RegExp(`(val ${name} = Color\\(0xFF)[0-9A-Fa-f]{6}\\)`);
      replace = `$1${hex(value)})`;
    }
    if (!pattern.test(text)) throw new Error(`${PATHS[file]}: no colour ${name} to set`);
    text = text.replace(pattern, replace);
  }
  return text;
}

/** The block between the two marker lines, written fresh. */
function block(text, file, lines, comment) {
  const close = comment === "/*" ? " */" : "";
  const begin = `${comment} tokens: written by scripts/tokens.mjs from docs/design/tokens.json${close}`;
  const end = `${comment} tokens: end${close}`;
  const start = text.indexOf(begin);
  const stop = text.indexOf(end);
  if (start < 0 || stop < start) throw new Error(`${PATHS[file]}: the tokens markers are missing`);
  const indent = text.slice(text.lastIndexOf("\n", start) + 1, start);
  return text.slice(0, start) + [begin, ...lines.map((l) => indent + l), indent + end].join("\n") + text.slice(stop + end.length);
}

const camel = (name) => name.replace(/-(\w)/g, (_, c) => c.toUpperCase());

function sizes(file, text) {
  const { radius, type, motion, size, timing } = TOKENS;
  if (file === "theme") {
    return block(text, file, [
      `out property <length> radius-button: ${radius.button}px;`,
      `out property <length> radius-key: ${radius.key}px * key-round;`,
      `out property <length> radius-card: ${radius.l}px;`,
      `out property <length> radius-sheet: ${radius.sheet}px;`,
      `out property <length> type-key: ${type.key}px * text-scale;`,
      `out property <length> type-home: ${type.home}px * text-scale;`,
      `out property <length> type-timer: ${type.timer}px * text-scale;`,
      `out property <duration> press: still || light ? 0ms : ${motion.press}ms;`,
      `out property <duration> slide: still || light ? 0ms : ${motion.slide}ms;`,
      `out property <length> button-height: ${size.button}px;`,
      `out property <length> panic-height: ${size.panic}px;`,
      `out property <length> sidebar-width: ${size.sidebar}px;`,
      `out property <length> sidebar-folded: ${size["sidebar-folded"]}px;`,
      `out property <length> key-gap: ${size["key-gap"]}px * key-space;`,
      `out property <length> drag-start: ${timing["drag-start-px"]}px;`,
      `out property <duration> long-press: ${timing["long-press-ms"]}ms;`,
      `out property <duration> undo-time: ${timing["undo-ms"]}ms;`,
    ], "//");
  }
  if (file === "phoneTokens") {
    return block(text, file, [
      "/** The final design's sizes (hand-off, 19 December 2026). */",
      "object Final {",
      `    val radiusButton = ${radius.button}.dp`,
      `    val radiusKey = ${radius["key-phone"]}.dp`,
      `    val radiusCard = ${radius.l}.dp`,
      `    val radiusSheet = ${radius.sheet}.dp`,
      `    val typeKey = ${type.key}.sp`,
      `    val typeHome = ${type.home}.sp`,
      `    val typeTimer = ${type.timer}.sp`,
      `    val buttonMain = ${size["button-phone"]}.dp`,
      `    val panic = ${size["panic-phone"]}.dp`,
      `    val target = ${TOKENS.target.android}.dp`,
      `    val keyGap = ${size["key-gap"]}.dp`,
      `    const val PRESS = ${motion.press}`,
      `    const val SLIDE = ${motion.slide}`,
      `    const val UNDO_MS = ${timing["undo-ms"]}L`,
      `    const val LONG_PRESS_MS = ${timing["long-press-ms"]}L`,
      "}",
    ], "//");
  }
  if (file === "site") {
    return block(text, file, [
      `--radius-button: ${radius.button}px;`,
      `--radius-key: ${radius.key}px;`,
      `--radius-card: ${radius.l}px;`,
      `--radius-sheet: ${radius.sheet}px;`,
      `--type-key: ${type.key}px;`,
      `--type-home: ${type.home}px;`,
      `--type-timer: ${type.timer}px;`,
      `--press: ${motion.press}ms;`,
      `--slide: ${motion.slide}ms;`,
      `--button-height: ${size.button}px;`,
      `--sidebar-edge: ${C.edge.toUpperCase()};`,
      `--needs-you: ${C["needs-you"].toUpperCase()};`,
    ], "/*");
  }
  return text;
}

/** Each file as it should be, beside what it is now. */
export function plan() {
  return Object.entries(PATHS).map(([file, path]) => {
    const now = readFileSync(join(ROOT, path), "utf8");
    let want = now;
    if (COLOURS[file]) want = setColours(file, want);
    want = sizes(file, want);
    return { file, path, now, want };
  });
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const check = process.argv.includes("--check");
  let stale = 0;
  for (const { path, now, want } of plan()) {
    if (now === want) continue;
    stale += 1;
    if (check) console.log(`${path} is out of step with docs/design/tokens.json`);
    else writeFileSync(join(ROOT, path), want);
  }
  if (check && stale) process.exit(1);
  console.log(check ? "Tokens: every file matches." : `Tokens: wrote ${stale} file(s).`);
}
