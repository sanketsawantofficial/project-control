// The KreZ mark (plan 4.16, owner 11 Dec): the owner's own logo, a slanted K and Z of
// white bars with orange sweeps, redrawn as clean vectors from docs/design/logo/owner-logo.webp
// (the owner's picture, used as given). Writes the SVG sources and the Android icon vectors;
// the PNG and .ico files are rendered from the SVGs (docs/design/logo/README.md). The PC
// window draws the same paths (pc/app/ui/parts.slint, Mark) and so does the phone (ui/Mark.kt).
import fs from 'node:fs';

// Three layers, drawn in this order, on the owner's picture's grid (half size: 768 by 512)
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
  tile: '#0C0C0E',
};
// The glyph spans 111..644 by 153..416; its centre, and the tile around it
const CX = 377.5, CY = 284.5, W = 533;
const TILE = W / 0.8; // the glyph is 80 % of the tile's width
const BLEED = W / 0.58; // full bleed: the glyph inside the 66-unit safe circle of 108

const defs = `<defs>` +
  `<linearGradient id="kz-top" x1="1" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${COLOURS.amber}"/><stop offset="1" stop-color="${COLOURS.red}"/></linearGradient>` +
  `<linearGradient id="kz-leg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="${COLOURS.amber}"/><stop offset="1" stop-color="${COLOURS.red}"/></linearGradient>` +
  `<linearGradient id="kz-bar" x1="0" y1="0" x2="1" y2="0"><stop offset="0.42" stop-color="${COLOURS.white}"/><stop offset="0.7" stop-color="${COLOURS.orange}"/><stop offset="1" stop-color="${COLOURS.red}"/></linearGradient>` +
  `</defs>`;
const glyph = `<path d="${LAYERS.bar}" fill="url(#kz-bar)"/><path d="${LAYERS.white}" fill="${COLOURS.white}"/>` +
  `<path d="${LAYERS.top}" fill="url(#kz-top)"/><path d="${LAYERS.leg}" fill="url(#kz-leg)"/>`;
const box = (side) => `${CX - side / 2} ${CY - side / 2} ${side} ${side}`;
const svg = (side, background) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${box(side)}" role="img" aria-label="Logo">${defs}${background}${glyph}</svg>\n`;
const tile = svg(TILE, `<rect x="${CX - TILE / 2}" y="${CY - TILE / 2}" width="${TILE}" height="${TILE}" rx="${(TILE * 14) / 64}" fill="${COLOURS.tile}"/>`);
const square = svg(BLEED, `<rect x="${CX - BLEED / 2}" y="${CY - BLEED / 2}" width="${BLEED}" height="${BLEED}" fill="${COLOURS.tile}"/>`);

// Android's adaptive icon (Android 8 and newer only, so gradients are fine): 108 units
const scale = 108 / BLEED;
const gradient = (x1, y1, x2, y2, stops) =>
  `            <aapt:attr name="android:fillColor">\n` +
  `                <gradient android:type="linear" android:startX="${x1}" android:startY="${y1}" android:endX="${x2}" android:endY="${y2}">\n` +
  stops.map(([at, colour]) => `                    <item android:offset="${at}" android:color="#FF${colour.slice(1)}"/>\n`).join('') +
  `                </gradient>\n            </aapt:attr>\n`;
const vector = (mono) =>
  `<?xml version="1.0" encoding="utf-8"?>\n<!-- Written by scripts/logo.mjs: the KreZ mark (plan 4.16), in the 66dp safe zone -->\n` +
  `<vector xmlns:android="http://schemas.android.com/apk/res/android"\n    xmlns:aapt="http://schemas.android.com/aapt"\n    android:width="108dp" android:height="108dp"\n    android:viewportWidth="108" android:viewportHeight="108">\n` +
  `    <group android:scaleX="${scale.toFixed(5)}" android:scaleY="${scale.toFixed(5)}" android:translateX="${(54 - CX * scale).toFixed(3)}" android:translateY="${(54 - CY * scale).toFixed(3)}">\n` +
  (mono
    ? Object.values(LAYERS).map((d) => `        <path android:fillColor="#FFFFFFFF" android:pathData="${d}"/>\n`).join('')
    : `        <path android:pathData="${LAYERS.bar}">\n` + gradient(366, 0, 640, 0, [[0.42, COLOURS.white], [0.7, COLOURS.orange], [1, COLOURS.red]]) + `        </path>\n` +
      `        <path android:fillColor="#FFFFFFFF" android:pathData="${LAYERS.white}"/>\n` +
      `        <path android:pathData="${LAYERS.top}">\n` + gradient(644, 153, 373, 217, [[0, COLOURS.amber], [1, COLOURS.red]]) + `        </path>\n` +
      `        <path android:pathData="${LAYERS.leg}">\n` + gradient(235, 294, 396, 416, [[0, COLOURS.amber], [1, COLOURS.red]]) + `        </path>\n`) +
  `    </group>\n</vector>\n`;

const files = {
  'docs/design/logo/mark.svg': tile,
  'docs/design/logo/mark-square.svg': square,
  'site/public/logo.svg': tile,
  'phone/androidApp/src/main/res/drawable-v26/ic_launcher_foreground.xml': vector(false),
  'phone/androidApp/src/main/res/drawable-v26/ic_launcher_mono.xml': vector(true),
  // The watch deck's icon is the phone app's
  'phone/wearApp/src/main/res/drawable-v26/ic_launcher_foreground.xml': vector(false),
  'phone/wearApp/src/main/res/drawable-v26/ic_launcher_mono.xml': vector(true),
};
if (process.argv[1] && import.meta.url.endsWith(process.argv[1].split('/').pop())) {
  fs.mkdirSync(new URL('../phone/androidApp/src/main/res/drawable-v26/', import.meta.url), { recursive: true });
  fs.mkdirSync(new URL('../phone/wearApp/src/main/res/drawable-v26/', import.meta.url), { recursive: true });
  for (const [path, text] of Object.entries(files)) fs.writeFileSync(new URL(`../${path}`, import.meta.url), text);
  console.log(`logo: wrote ${Object.keys(files).length} files`);
}
