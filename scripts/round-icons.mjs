// Rounds the corners of every outline icon (owner, 11 December 2026: "icons should not
// have sharp edges, rounded in nature"). Where two straight lines meet at a corner, the
// corner becomes a small curve (radius 2 on the 24 px grid, less on short lines). Curves
// and arcs stay as drawn. Runs on the PC's and the phone's icon lists (kept identical),
// the PC theme's own icons, and the website's 24 px icons. Safe to run again: a rounded
// corner has no sharp corner left to round.
//
//   node scripts/round-icons.mjs
import { readFileSync, writeFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

const RADIUS = 2;
const ROOT = new URL("..", import.meta.url).pathname;

const tokens = (d) => d.match(/[a-zA-Z]|-?(?:\d+\.?\d*|\.\d+)(?:e-?\d+)?/g) ?? [];
const ARGS = { M: 2, L: 2, H: 1, V: 1, C: 6, S: 4, Q: 4, T: 2, A: 7, Z: 0 };
const fmt = (n) => {
  const s = (Math.round(n * 100) / 100).toFixed(2).replace(/\.?0+$/, "");
  return s === "-0" ? "0" : s;
};
const pt = (p) => `${fmt(p[0])} ${fmt(p[1])}`;

/** A path as subpaths of absolute segments: {kind: "line"|"curve", to, text}. */
function parse(d) {
  const t = tokens(d);
  const subs = [];
  let i = 0, cmd = "", cur = [0, 0], start = [0, 0], sub = null;
  while (i < t.length) {
    if (/[a-zA-Z]/.test(t[i])) cmd = t[i++];
    const up = cmd.toUpperCase(), rel = cmd !== up;
    const n = ARGS[up];
    if (n === undefined) throw new Error(`unknown command ${cmd} in ${d}`);
    if (up === "Z") {
      if (sub) { sub.closed = true; subs.push(sub); sub = null; }
      cur = start;
      continue;
    }
    const a = t.slice(i, i + n).map(Number);
    i += n;
    const off = (x, y) => (rel ? [cur[0] + x, cur[1] + y] : [x, y]);
    if (up === "M") {
      if (sub) subs.push(sub);
      cur = start = off(a[0], a[1]);
      sub = { start: cur, segs: [], closed: false };
      cmd = rel ? "l" : "L"; // more pairs after M are lines
      continue;
    }
    if (!sub) sub = { start: cur, segs: [], closed: false };
    let to, text;
    if (up === "L") { to = off(a[0], a[1]); sub.segs.push({ kind: "line", to }); }
    else if (up === "H") { to = [rel ? cur[0] + a[0] : a[0], cur[1]]; sub.segs.push({ kind: "line", to }); }
    else if (up === "V") { to = [cur[0], rel ? cur[1] + a[0] : a[0]]; sub.segs.push({ kind: "line", to }); }
    else {
      const pts = [];
      if (up === "A") {
        to = off(a[5], a[6]);
        text = `A${fmt(a[0])} ${fmt(a[1])} ${fmt(a[2])} ${a[3]} ${a[4]} ${pt(to)}`;
      } else {
        for (let k = 0; k < n; k += 2) pts.push(off(a[k], a[k + 1]));
        to = pts[pts.length - 1];
        text = up + pts.map(pt).join(" ");
      }
      sub.segs.push({ kind: "curve", to, text });
    }
    cur = to;
  }
  if (sub) subs.push(sub);
  return subs;
}

const sub2 = (a, b) => [a[0] - b[0], a[1] - b[1]];
const len = (v) => Math.hypot(v[0], v[1]);
const toward = (from, to, dist) => {
  const v = sub2(to, from), l = len(v);
  return [from[0] + (v[0] / l) * dist, from[1] + (v[1] / l) * dist];
};

/** The cut at a corner B between lines A→B and B→C, or 0 for no rounding. */
function cut(A, B, C) {
  const u = sub2(A, B), v = sub2(C, B), lu = len(u), lv = len(v);
  if (lu < 0.6 || lv < 0.6) return 0;
  const cos = (u[0] * v[0] + u[1] * v[1]) / (lu * lv);
  if (cos < -0.985) return 0; // nearly straight on
  const r = Math.min(RADIUS, lu / 2, lv / 2);
  return r < 0.3 ? 0 : r;
}

function roundSub(sub) {
  const pts = [sub.start, ...sub.segs.map((s) => s.to)];
  const segs = sub.segs.slice();
  const n = segs.length;
  if (sub.closed && len(sub2(pts[n], sub.start)) > 0.01) {
    segs.push({ kind: "line", to: sub.start });
    pts.push(sub.start);
  }
  const m = segs.length;
  // corner k sits at the end of segs[k] (point pts[k+1]); for a closed path the last
  // corner is at the start, between segs[m-1] and segs[0]
  const cuts = new Array(m).fill(0);
  for (let k = 0; k < m; k++) {
    const last = k === m - 1;
    if (last && !sub.closed) continue;
    const next = last ? 0 : k + 1;
    if (segs[k].kind !== "line" || segs[next].kind !== "line") continue;
    const A = pts[k], B = pts[k + 1], C = pts[next + 1];
    cuts[k] = cut(A, B, C);
  }
  const startCut = sub.closed ? cuts[m - 1] : 0;
  let begin = sub.start;
  if (startCut) begin = toward(sub.start, pts[1], startCut);
  let out = `M${pt(begin)}`;
  for (let k = 0; k < m; k++) {
    const s = segs[k], B = pts[k + 1];
    if (s.kind === "curve") { out += s.text; continue; }
    if (cuts[k]) {
      const next = k === m - 1 ? 0 : k + 1;
      const C = pts[next + 1];
      const before = toward(B, pts[k], cuts[k]);
      const after = toward(B, C, cuts[k]);
      out += `L${pt(before)}Q${pt(B)} ${pt(after)}`;
      if (k === m - 1) break; // closed: back at the rounded start
    } else if (!(k === m - 1 && sub.closed && !startCut)) {
      out += `L${pt(B)}`;
    }
  }
  return out + (sub.closed ? "Z" : "");
}

export function roundIcon(d) {
  return parse(d).map(roundSub).join(" ");
}

function rewrite(file, pattern, wrap) {
  const path = join(ROOT, file);
  const text = readFileSync(path, "utf8");
  let count = 0;
  const next = text.replace(pattern, (...m) => { count++; return wrap(m, roundIcon); });
  if (next !== text) writeFileSync(path, next);
  console.log(`${file}: ${count} icons`);
}

if (process.argv[1] && process.argv[1].endsWith("round-icons.mjs")) {
  rewrite("pc/app/src/icons.rs", /\("([A-Za-z]+)", "([^"]+)"\)/g, ([, name, d], r) => `("${name}", "${r(d)}")`);
  rewrite("phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui/Icons.kt", /"([A-Za-z]+)" to "([^"]+)"/g, ([, name, d], r) => `"${name}" to "${r(d)}"`);
  rewrite("pc/app/ui/theme.slint", /(out property <string> [\w-]+: )"(M[^"]+)";/g, ([, head, d], r) => `${head}"${r(d)}";`);
  for (const dir of ["site/src/pages", "site/src/components"]) {
    for (const f of readdirSync(join(ROOT, dir)).filter((f) => f.endsWith(".astro"))) {
      rewrite(`${dir}/${f}`, /(<svg class="(?:ic|dl-icon)"[^>]*>(?:<[^>]+>)*?<path d=")([^"]+)(")/g, ([, head, d, tail], r) => `${head}${r(d)}${tail}`);
    }
  }
}

// The PC screens' own inline icons (icon: "M…", path: "M…"), and the website's doodles.
// The logo's mark (commands: in parts.slint) is a filled shape and stays as drawn.
if (process.argv[1] && process.argv[1].endsWith("round-icons.mjs")) {
  for (const f of readdirSync(join(ROOT, "pc/app/ui")).filter((f) => f.endsWith(".slint"))) {
    rewrite(`pc/app/ui/${f}`, /((?:icon|path): )"(M[^"]+)"/g, ([, head, d], r) => `${head}"${r(d)}"`);
  }
  rewrite("site/src/pages/index.astro", /(<svg class="doodle"[^>]*>[\s\S]*?<\/svg>)/g, ([svg], r) =>
    svg.replace(/(<path[^>]* d=")([^"]+)(")/g, (_, a, d, b) => a + r(d) + b));
}
