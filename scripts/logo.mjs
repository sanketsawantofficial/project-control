// The KreZ mark (plan 4.35, owner 18 Dec): a deck key, its outline open at the bottom right
// where the owner's KZ sits (plan 4.16, docs/design/logo/owner-logo.webp), with a shaded
// face and an orange status light, like a key on the deck. Writes the SVG sources, the
// Android icon vectors, the PC window's Mark (pc/app/ui/parts.slint) and the phone's
// (ui/Mark.kt); the PNG and .ico files are rendered from the SVGs (docs/design/logo/README.md).
//
//   node scripts/logo.mjs
//
// Everything is drawn on a 512 board. Two versions: big, and small for 40 px and under
// (a thicker outline, a bigger KZ, no light), so the key still reads in a taskbar or a tab.
// Every shape is a filled path (no strokes), so SVG, Slint, Compose and Android match.
// The Christmas hat (plan 4.34) is drawn here too, so it sits the same way on the website's
// logo, the PC window's and the phone's.
import fs from 'node:fs';

// The owner's KZ, four layers on their own grid (768 by 512); the glyph spans 111..644 by 153..416
export const LAYERS = {
  // The Z's bottom bar: white on the left, sweeping to orange on the right
  bar: 'M389 355H640L594 407Q586 416 572 416H408Q398 416 391 409L369 386Q366 382 370 378Z',
  // The K's stem and arm, and the Z's diagonal
  white: 'M192 153H256L219 272L342 153H424L287 290L232 338L207 313L175 416H111Z M511 221H602L464 356H389Z',
  // The Z's top bar
  top: 'M437 153H622Q644 153 634 175L602 217H373Z',
  // The K's leg
  leg: 'M290 294L396 416H301L235 341Z',
};
export const COLOURS = {
  white: '#FFFFFF',
  amber: '#FFC21A',
  orange: '#FFB13B',
  red: '#FF4D00',
  light: '#F7931E',
  faceTop: '#2B2833',
  faceBottom: '#15141A',
  tile: '#0C0C0E',
};
// inset: the outline's outer edge from the board's edge; line: its width; kz: the KZ's
// width, its right and bottom edges; gapY, gapX: how far the outline stops short of the KZ
// (the bottom edge must stop after its corner, so it keeps a straight piece)
export const GEO = {
  big: { inset: 64, line: 30, kz: 230, right: 446, bottom: 444, gapY: 58, gapX: 52, light: 18 },
  small: { inset: 34, line: 48, kz: 280, right: 476, bottom: 476, gapY: 46, gapX: 30, light: 0 },
};
// How much of each square the board fills: the app tile, the maskable web icon (inside its
// 40 % safe circle) and Android's adaptive icon (inside the 66 of 108 safe circle)
const TILE = 0.82, MASKABLE = 0.78, ADAPTIVE = 0.62;

const n = (v) => String(+v.toFixed(2));
// Moves a KZ layer onto the board: scale s, then shift
function move(d, s, tx, ty) {
  const out = [];
  const t = d.match(/[A-Za-z]|-?\d+(?:\.\d+)?/g);
  let cmd = '', i = 0;
  while (i < t.length) {
    if (/[A-Za-z]/.test(t[i])) { cmd = t[i++]; out.push(cmd); if (cmd === 'Z') continue; }
    if (cmd === 'H') out.push(n(+t[i++] * s + tx));
    else if (cmd === 'V') out.push(n(+t[i++] * s + ty));
    else { out.push(`${n(+t[i++] * s + tx)} ${n(+t[i++] * s + ty)}`); }
  }
  return out.join(' ').replace(/ ?([A-Za-z]) ?/g, '$1');
}
// The box around a path's points (control points included, as the gradients use)
function box(d) {
  const t = d.match(/[A-Za-z]|-?\d+(?:\.\d+)?/g);
  const xs = [], ys = [];
  let cmd = '', i = 0;
  while (i < t.length) {
    if (/[A-Za-z]/.test(t[i])) { cmd = t[i++]; if (cmd === 'Z') continue; }
    if (cmd === 'H') xs.push(+t[i++]);
    else if (cmd === 'V') ys.push(+t[i++]);
    else { xs.push(+t[i++]); ys.push(+t[i++]); }
  }
  return { x: Math.min(...xs), y: Math.min(...ys), w: Math.max(...xs) - Math.min(...xs), h: Math.max(...ys) - Math.min(...ys) };
}

// One version's shapes on the board
export function look(g) {
  const h = g.line / 2, a = g.inset + h, b = 512 - g.inset - h, r = (512 - 2 * g.inset) * 0.16;
  const kh = (g.kz * 263) / 533;
  const gapY = b - kh - g.gapY, gapX = b - g.kz - g.gapX, ro = r + h, ri = r - h;
  // The outline, open at the bottom right, with round ends
  const frame = `M${n(b + h)} ${n(gapY)}V${n(a + r)}A${n(ro)} ${n(ro)} 0 0 0 ${n(b - r)} ${n(a - h)}H${n(a + r)}A${n(ro)} ${n(ro)} 0 0 0 ${n(a - h)} ${n(a + r)}` +
    `V${n(b - r)}A${n(ro)} ${n(ro)} 0 0 0 ${n(a + r)} ${n(b + h)}H${n(gapX)}A${n(h)} ${n(h)} 0 0 0 ${n(gapX)} ${n(b - h)}` +
    `H${n(a + r)}A${n(ri)} ${n(ri)} 0 0 1 ${n(a + h)} ${n(b - r)}V${n(a + r)}A${n(ri)} ${n(ri)} 0 0 1 ${n(a + r)} ${n(a + h)}` +
    `H${n(b - r)}A${n(ri)} ${n(ri)} 0 0 1 ${n(b - h)} ${n(a + r)}V${n(gapY)}A${n(h)} ${n(h)} 0 0 0 ${n(b + h)} ${n(gapY)}Z`;
  // The key's face, under the outline's centre line
  const face = `M${n(a + r)} ${n(a)}H${n(b - r)}A${n(r)} ${n(r)} 0 0 1 ${n(b)} ${n(a + r)}V${n(b - r)}A${n(r)} ${n(r)} 0 0 1 ${n(b - r)} ${n(b)}` +
    `H${n(a + r)}A${n(r)} ${n(r)} 0 0 1 ${n(a)} ${n(b - r)}V${n(a + r)}A${n(r)} ${n(r)} 0 0 1 ${n(a + r)} ${n(a)}Z`;
  const s = g.kz / 533, tx = g.right - 644 * s, ty = g.bottom - 416 * s;
  const kz = Object.fromEntries(Object.entries(LAYERS).map(([k, d]) => [k, move(d, s, tx, ty)]));
  const light = g.light ? { x: 512 - g.inset - g.line - 46, y: g.inset + g.line + 46, r: g.light } : null;
  return {
    face, frame, kz, light,
    boxes: { face: { x: a, y: a, w: b - a, h: b - a }, frame: { x: g.inset, y: g.inset, w: 512 - 2 * g.inset, h: 512 - 2 * g.inset }, ...Object.fromEntries(Object.entries(kz).map(([k, d]) => [k, box(d)])) },
  };
}
const BIG = look(GEO.big), SMALL = look(GEO.small);

// The Santa hat (plan 4.34; owner, 23 Dec: worn a little tilted and lined up with the logo).
// Drawn upright around the middle of its fur band, 48 wide, then tilted and set down on the
// outline's top right corner, where the band follows the corner's curve. `edge` is the thin
// dark line round the fur: without it white fur runs into the white outline, or a white page
const HAT = {
  tilt: 24, // degrees, to the right
  size: 0.92, // of a hat as wide as 48 % of the small mark; the big mark's is smaller with its outline
  edge: 2,
  cloth: 'M-19.5 -2C-16 -16 -8 -29 4 -32.5C14 -35.4 24.5 -30 27 -17.5L22 -16C20.5 -20 18 -22 15.5 -22.5C18 -16 19 -9 19.5 -2Z',
  fold: 'M15.5 -22.5C18 -16 19 -9 19.5 -2L13 -2C14 -10 12.5 -17 8.5 -21.5C11 -23.2 13.5 -23.3 15.5 -22.5Z',
  band: { w: 48, h: 12 },
  bobble: { x: 25, y: -13.5, r: 6.4 },
};
export const HAT_COLOURS = { cloth: '#D9443F', fold: '#B5322E', edge: COLOURS.tile, fur: '#F5F5F7' };
// The hat for one version of the mark, on the tile's own 512 board (not the 82 % the key fills)
export function hatOn(g) {
  const tile = (u) => (512 * (1 - TILE)) / 2 + TILE * u;
  const round = TILE * ((512 - 2 * g.inset) * 0.16 + g.line / 2); // the outline's outer corner
  const middle = { x: tile(512 - g.inset) - round, y: tile(g.inset) + round };
  const turn = (HAT.tilt * Math.PI) / 180, sin = Math.sin(turn), cos = Math.cos(turn);
  const k = 5.12 * HAT.size * ((512 - 2 * g.inset) / (512 - 2 * GEO.small.inset));
  const put = (x, y) => [middle.x + round * sin + k * (x * cos - y * sin), middle.y - round * cos + k * (x * sin + y * cos)];
  const at = (x, y) => put(x, y).map(n).join(' ');
  const path = (d) => d.replace(/(-?[\d.]+) (-?[\d.]+)/g, (_, x, y) => at(+x, +y)).replace(/(\d) (?=[A-Z])/g, '$1');
  const bar = (more) => {
    const r = HAT.band.h / 2 + more, x = HAT.band.w / 2 - HAT.band.h / 2, a = `A${n(r * k)} ${n(r * k)} 0 0 1 `;
    return `M${at(-x, -r)}L${at(x, -r)}${a}${at(x, r)}L${at(-x, r)}${a}${at(-x, -r)}Z`;
  };
  const ball = (more) => {
    const { x, y } = HAT.bobble, r = HAT.bobble.r + more, a = `A${n(r * k)} ${n(r * k)} 0 1 1 `;
    return `M${at(x - r, y)}${a}${at(x + r, y)}${a}${at(x - r, y)}Z`;
  };
  return [
    ['cloth', path(HAT.cloth)], ['fold', path(HAT.fold)],
    ['edge', bar(HAT.edge) + ball(HAT.edge * 0.8)], ['fur', bar(0) + ball(0)],
  ];
}

// SVG
const defs = `<defs>` +
  `<linearGradient id="kz-face" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${COLOURS.faceTop}"/><stop offset="1" stop-color="${COLOURS.faceBottom}"/></linearGradient>` +
  `<linearGradient id="kz-top" x1="1" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${COLOURS.amber}"/><stop offset="1" stop-color="${COLOURS.red}"/></linearGradient>` +
  `<linearGradient id="kz-leg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="${COLOURS.amber}"/><stop offset="1" stop-color="${COLOURS.red}"/></linearGradient>` +
  `<linearGradient id="kz-bar" x1="0" y1="0" x2="1" y2="0"><stop offset="0.42" stop-color="${COLOURS.white}"/><stop offset="0.7" stop-color="${COLOURS.orange}"/><stop offset="1" stop-color="${COLOURS.red}"/></linearGradient>` +
  `</defs>`;
const shapes = (L) => `<path d="${L.face}" fill="url(#kz-face)"/><path d="${L.frame}" fill="${COLOURS.white}"/>` +
  (L.light ? `<circle cx="${L.light.x}" cy="${L.light.y}" r="${L.light.r}" fill="${COLOURS.light}"/>` : '') +
  `<path d="${L.kz.bar}" fill="url(#kz-bar)"/><path d="${L.kz.white}" fill="${COLOURS.white}"/>` +
  `<path d="${L.kz.top}" fill="url(#kz-top)"/><path d="${L.kz.leg}" fill="url(#kz-leg)"/>`;
const svg = (L, fill, round) => {
  const off = n((512 * (1 - fill)) / 2);
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" role="img" aria-label="Logo">${defs}` +
    `<rect width="512" height="512"${round ? ` rx="${(512 * 14) / 64}"` : ''} fill="${COLOURS.tile}"/>` +
    `<g transform="translate(${off} ${off}) scale(${fill})">${shapes(L)}</g></svg>\n`;
};

// Android's adaptive icon (Android 8 and newer only, so gradients are fine): 108 units
const scale = (108 * ADAPTIVE) / 512;
const gradient = (x1, y1, x2, y2, stops) =>
  `            <aapt:attr name="android:fillColor">\n` +
  `                <gradient android:type="linear" android:startX="${n(x1)}" android:startY="${n(y1)}" android:endX="${n(x2)}" android:endY="${n(y2)}">\n` +
  stops.map(([at, colour]) => `                    <item android:offset="${at}" android:color="#FF${colour.slice(1)}"/>\n`).join('') +
  `                </gradient>\n            </aapt:attr>\n`;
const amberRed = [[0, COLOURS.amber], [1, COLOURS.red]];
const barStops = [[0.42, COLOURS.white], [0.7, COLOURS.orange], [1, COLOURS.red]];
const circle = (c) => `M${n(c.x - c.r)} ${n(c.y)}A${c.r} ${c.r} 0 1 0 ${n(c.x + c.r)} ${n(c.y)}A${c.r} ${c.r} 0 1 0 ${n(c.x - c.r)} ${n(c.y)}Z`;
const vector = (mono) => {
  const L = BIG, B = L.boxes, solid = (d, c) => `        <path android:fillColor="#FF${c.slice(1)}" android:pathData="${d}"/>\n`;
  const shaded = (d, g) => `        <path android:pathData="${d}">\n${g}        </path>\n`;
  return `<?xml version="1.0" encoding="utf-8"?>\n<!-- Written by scripts/logo.mjs: the KreZ key mark (plan 4.35), in the 66dp safe zone -->\n` +
    `<vector xmlns:android="http://schemas.android.com/apk/res/android"\n    xmlns:aapt="http://schemas.android.com/aapt"\n    android:width="108dp" android:height="108dp"\n    android:viewportWidth="108" android:viewportHeight="108">\n` +
    `    <group android:scaleX="${scale.toFixed(5)}" android:scaleY="${scale.toFixed(5)}" android:translateX="${(54 - 256 * scale).toFixed(3)}" android:translateY="${(54 - 256 * scale).toFixed(3)}">\n` +
    (mono
      // Themed icons: one colour, so the face is left out and the outline, light and KZ stay
      ? [L.frame, circle(L.light), ...Object.values(L.kz)].map((d) => solid(d, COLOURS.white)).join('')
      : shaded(L.face, gradient(256, B.face.y, 256, B.face.y + B.face.h, [[0, COLOURS.faceTop], [1, COLOURS.faceBottom]])) +
        solid(L.frame, COLOURS.white) + solid(circle(L.light), COLOURS.light) +
        shaded(L.kz.bar, gradient(B.bar.x, 0, B.bar.x + B.bar.w, 0, barStops)) +
        solid(L.kz.white, COLOURS.white) +
        shaded(L.kz.top, gradient(B.top.x + B.top.w, B.top.y, B.top.x, B.top.y + B.top.h, amberRed)) +
        shaded(L.kz.leg, gradient(B.leg.x, B.leg.y, B.leg.x + B.leg.w, B.leg.y + B.leg.h, amberRed))) +
    `    </group>\n</vector>\n`;
};

// The PC window's Mark: each shape sized to its own box, so the gradients match the SVG's
const f = (v) => v.toFixed(5);
const at = (u) => f((1 - TILE) / 2 + (TILE * u) / 512);
const len = (u) => f((TILE * u) / 512);
const FILLS = {
  face: `@linear-gradient(180deg, ${COLOURS.faceTop} 0%, ${COLOURS.faceBottom} 100%)`,
  frame: COLOURS.white,
  bar: `@linear-gradient(90deg, ${COLOURS.white} 42%, ${COLOURS.orange} 70%, ${COLOURS.red} 100%)`,
  white: COLOURS.white,
  top: `@linear-gradient(225deg, ${COLOURS.amber} 0%, ${COLOURS.red} 100%)`,
  leg: `@linear-gradient(135deg, ${COLOURS.amber} 0%, ${COLOURS.red} 100%)`,
};
const slintLook = (L, pad) => {
  const paths = { face: L.face, frame: L.frame, ...L.kz };
  const order = ['face', 'frame', 'light', 'bar', 'white', 'top', 'leg'];
  return order.map((k) => {
    if (k === 'light') {
      if (!L.light) return '';
      const c = L.light;
      return `${pad}Rectangle {\n${pad}    x: root.size * ${at(c.x - c.r)};\n${pad}    y: root.size * ${at(c.y - c.r)};\n` +
        `${pad}    width: root.size * ${len(2 * c.r)};\n${pad}    height: self.width;\n${pad}    border-radius: self.width / 2;\n${pad}    background: ${COLOURS.light};\n${pad}}\n`;
    }
    const b = L.boxes[k];
    return `${pad}Path {\n${pad}    x: root.size * ${at(b.x)};\n${pad}    y: root.size * ${at(b.y)};\n` +
      `${pad}    width: root.size * ${len(b.w)};\n${pad}    height: root.size * ${len(b.h)};\n` +
      `${pad}    viewbox-x: ${n(b.x)};\n${pad}    viewbox-y: ${n(b.y)};\n${pad}    viewbox-width: ${n(b.w)};\n${pad}    viewbox-height: ${n(b.h)};\n` +
      `${pad}    fill: ${FILLS[k]};\n${pad}    commands: "${paths[k]}";\n${pad}}\n`;
  }).join('');
};
const slint = `    // logo.mjs: begin (written by scripts/logo.mjs)\n` +
  `    Rectangle {\n        border-radius: root.size * 14 / 64;\n        background: ${COLOURS.tile};\n` +
  `        if root.size > 40px: Rectangle {\n${slintLook(BIG, '            ')}        }\n` +
  `        if root.size <= 40px: Rectangle {\n${slintLook(SMALL, '            ')}        }\n` +
  `    }\n    // logo.mjs: end`;

// The PC window's hat: every shape in one box a little bigger than the mark, as one picture
const HAT_BOX = { x: 180, y: -80, w: 380, h: 280 };
const slintHat = (g, pad) => hatOn(g).map(([k, d]) =>
  `${pad}Path {\n${pad}    x: root.mark * ${f(HAT_BOX.x / 512)};\n${pad}    y: root.mark * ${f(HAT_BOX.y / 512)};\n` +
  `${pad}    width: root.mark * ${f(HAT_BOX.w / 512)};\n${pad}    height: root.mark * ${f(HAT_BOX.h / 512)};\n` +
  `${pad}    viewbox-x: ${HAT_BOX.x};\n${pad}    viewbox-y: ${HAT_BOX.y};\n${pad}    viewbox-width: ${HAT_BOX.w};\n${pad}    viewbox-height: ${HAT_BOX.h};\n` +
  `${pad}    fill: ${HAT_COLOURS[k]};\n${pad}    commands: "${d}";\n${pad}}\n`).join('');
const slintHats = `    // logo.mjs: begin (written by scripts/logo.mjs)\n` +
  `    if root.mark > 40px: Rectangle {\n${slintHat(GEO.big, '        ')}    }\n` +
  `    if root.mark <= 40px: Rectangle {\n${slintHat(GEO.small, '        ')}    }\n    // logo.mjs: end`;

// The website's hat, over its 32 px logo; the page shows it in the season only
const hatSvg = `---\n// Written by scripts/logo.mjs: the Christmas hat (plan 4.34) on the small mark, over the top bar's logo\n---\n` +
  `<svg class="festive festive-hat" viewBox="0 0 512 512" aria-hidden="true">${hatOn(GEO.small).map(([k, d]) => `<path fill="${HAT_COLOURS[k]}" d="${d}"/>`).join('')}</svg>\n`;

// The phone's Mark
const kt = (L) => {
  const B = L.boxes, c = L.light;
  return `Look(\n        face = p("${L.face}"), faceTop = ${n(B.face.y)}f, faceBottom = ${n(B.face.y + B.face.h)}f,\n` +
    `        frame = p("${L.frame}"),\n` +
    `        bar = p("${L.kz.bar}"), barFrom = ${n(B.bar.x)}f, barTo = ${n(B.bar.x + B.bar.w)}f,\n` +
    `        white = p("${L.kz.white}"),\n` +
    `        top = p("${L.kz.top}"), topFrom = Offset(${n(B.top.x + B.top.w)}f, ${n(B.top.y)}f), topTo = Offset(${n(B.top.x)}f, ${n(B.top.y + B.top.h)}f),\n` +
    `        leg = p("${L.kz.leg}"), legFrom = Offset(${n(B.leg.x)}f, ${n(B.leg.y)}f), legTo = Offset(${n(B.leg.x + B.leg.w)}f, ${n(B.leg.y + B.leg.h)}f),\n` +
    `        light = ${c ? `${c.r}f, lightAt = Offset(${c.x}f, ${c.y}f)` : '0f, lightAt = Offset.Zero'},\n    )`;
};
const hex = (c) => `Color(0xFF${c.slice(1)})`;
const ktHat = (g) => `listOf(\n${hatOn(g).map(([k, d]) => `        ${hex(HAT_COLOURS[k])} to p("${d}"),`).join('\n')}\n    )`;
const kotlin = `package dev.projectcontrol.deck.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

// Written by scripts/logo.mjs. The KreZ mark (plan 4.35, docs/design/logo/): a deck key whose
// outline opens at the bottom right, where the owner's KZ sits, with a shaded face and an
// orange status light, on the black tile; the same shapes as the PC. 40 dp and under draws
// the small version: a thicker outline, a bigger KZ, no light.
private fun p(d: String): Path = PathParser().parsePathString(d).toPath()

private class Look(
    val face: Path, val faceTop: Float, val faceBottom: Float,
    val frame: Path,
    val bar: Path, val barFrom: Float, val barTo: Float,
    val white: Path,
    val top: Path, val topFrom: Offset, val topTo: Offset,
    val leg: Path, val legFrom: Offset, val legTo: Offset,
    val light: Float, val lightAt: Offset,
)

private val big by lazy {
    ${kt(BIG)}
}
private val small by lazy {
    ${kt(SMALL)}
}
private val amber = ${hex(COLOURS.amber)}
private val red = ${hex(COLOURS.red)}

// The Christmas hat, for each version of the mark, on the tile's own 512 board
private val hatOnBig by lazy {
    ${ktHat(GEO.big)}
}
private val hatOnSmall by lazy {
    ${ktHat(GEO.small)}
}

@Composable
internal fun Mark(size: Dp = 64.dp, label: String = "Logo") {
    val look = if (size <= 40.dp) small else big
    Canvas(Modifier.size(size).semantics { contentDescription = label }) {
        val w = this.size.width
        drawRoundRect(${hex(COLOURS.tile)}, cornerRadius = CornerRadius(w * 14f / 64f))
        // The 512 board fills ${Math.round(TILE * 100)} % of the tile, centred
        val u = w * ${TILE}f / 512f
        translate(w * ${n((1 - TILE) / 2)}f, w * ${n((1 - TILE) / 2)}f) {
            scale(u, u, pivot = Offset.Zero) {
                drawPath(look.face, Brush.verticalGradient(listOf(${hex(COLOURS.faceTop)}, ${hex(COLOURS.faceBottom)}), startY = look.faceTop, endY = look.faceBottom))
                drawPath(look.frame, Color.White)
                if (look.light > 0f) drawCircle(${hex(COLOURS.light)}, radius = look.light, center = look.lightAt)
                drawPath(look.bar, Brush.horizontalGradient(0.42f to Color.White, 0.7f to ${hex(COLOURS.orange)}, 1f to red, startX = look.barFrom, endX = look.barTo))
                drawPath(look.white, Color.White)
                drawPath(look.top, Brush.linearGradient(listOf(amber, red), start = look.topFrom, end = look.topTo))
                drawPath(look.leg, Brush.linearGradient(listOf(amber, red), start = look.legFrom, end = look.legTo))
            }
        }
    }
}

/** The hat over a mark of the same size, worn on its top right corner (plan 4.34). */
@Composable
internal fun MarkHat(size: Dp) {
    val hat = if (size <= 40.dp) hatOnSmall else hatOnBig
    Canvas(Modifier.size(size).clearAndSetSemantics { }) {
        val u = this.size.width / 512f
        scale(u, u, pivot = Offset.Zero) { for ((colour, path) in hat) drawPath(path, colour) }
    }
}
`;

export const files = {
  'docs/design/logo/mark.svg': svg(BIG, TILE, true),
  'docs/design/logo/mark-small.svg': svg(SMALL, TILE, true),
  'docs/design/logo/mark-square.svg': svg(BIG, MASKABLE, false),
  // The website shows its logo at 24 and 32 px (the top bar, the footer, the tab)
  'site/public/logo.svg': svg(SMALL, TILE, true),
  'site/src/components/Hat.astro': hatSvg,
  'phone/androidApp/src/main/res/drawable-v26/ic_launcher_foreground.xml': vector(false),
  'phone/androidApp/src/main/res/drawable-v26/ic_launcher_mono.xml': vector(true),
  // The watch deck's icon is the phone app's
  'phone/wearApp/src/main/res/drawable-v26/ic_launcher_foreground.xml': vector(false),
  'phone/wearApp/src/main/res/drawable-v26/ic_launcher_mono.xml': vector(true),
  'phone/shared/src/commonMain/kotlin/dev/projectcontrol/deck/ui/Mark.kt': kotlin,
};
// The blocks between the markers in the PC window's own files
export const blocks = { 'pc/app/ui/parts.slint': slint, 'pc/app/ui/festive.slint': slintHats };

if (process.argv[1] && import.meta.url.endsWith(process.argv[1].split('/').pop())) {
  const root = new URL('../', import.meta.url);
  for (const [path, text] of Object.entries(files)) fs.writeFileSync(new URL(path, root), text);
  for (const [path, block] of Object.entries(blocks)) {
    const before = fs.readFileSync(new URL(path, root), 'utf8');
    const after = before.replace(/ {4}\/\/ logo\.mjs: begin[\s\S]*?\/\/ logo\.mjs: end/, block);
    if (!after.includes(block)) throw new Error(`${path}: the logo.mjs markers are missing`);
    fs.writeFileSync(new URL(path, root), after);
  }
  console.log(`logo: wrote ${Object.keys(files).length + Object.keys(blocks).length} files`);
}
