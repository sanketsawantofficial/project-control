// The KreZ mark (plan 4.12, owner 11 Dec): a chunky, blocky KZ built from squares, like a
// streaming platform's badge, pixel orange on a black tile (owner, 11 Dec), drawn from scratch on a 64-unit grid. Writes the SVG
// sources and the Android icon vectors; the PNG and .ico files are rendered from
// the SVGs (docs/design/logo/README.md). The PC window draws the same paths
// (pc/app/ui/parts.slint, Mark) and so does the phone (ui/Mark.kt).
import fs from 'node:fs';

export const PATHS = [
  // A bold 13 by 9 pixel KZ, 4 units a pixel, every stroke two pixels thick: the K and the Z with a stepped diagonal
  'M6 14h8v4h-8z', 'M22 14h8v4h-8z', 'M34 14h24v4h-24z', 'M6 18h8v4h-8z',
  'M22 18h8v4h-8z', 'M34 18h24v4h-24z', 'M6 22h8v4h-8z', 'M18 22h8v4h-8z',
  'M50 22h8v4h-8z', 'M6 26h16v4h-16z', 'M46 26h8v4h-8z', 'M6 30h12v4h-12z',
  'M42 30h8v4h-8z', 'M6 34h16v4h-16z', 'M38 34h8v4h-8z', 'M6 38h8v4h-8z',
  'M18 38h8v4h-8z', 'M34 38h8v4h-8z', 'M6 42h8v4h-8z', 'M22 42h8v4h-8z',
  'M34 42h24v4h-24z', 'M6 46h8v4h-8z', 'M22 46h8v4h-8z', 'M34 46h24v4h-24z',
];
const INK = '#F7931E', TILE = '#0C0C0E';
// The glyph spans 6..58 by 14..50; this centres it.
const CX = 32, CY = 32;

const svg = (vb, body) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${vb}" role="img" aria-label="Logo">${body}</svg>\n`;
const ink = (dx = 0, dy = 0) => `<g fill="${INK}"${dx || dy ? ` transform="translate(${dx} ${dy})"` : ''}>${PATHS.map((d) => `<path d="${d}"/>`).join('')}</g>`;
const tile = svg('0 0 64 64', `<rect width="64" height="64" rx="14" fill="${TILE}"/>` + ink());
// Full bleed, 108 units: the glyph sits in the 66-unit safe circle (Android, maskable).
const square = svg('0 0 108 108', `<rect width="108" height="108" fill="${TILE}"/>` + ink(54 - CX, 54 - CY));

const vector = (colour) =>
  `<?xml version="1.0" encoding="utf-8"?>\n<!-- Written by scripts/logo.mjs: the KreZ mark (plan 4.12), in the 66dp safe zone -->\n` +
  `<vector xmlns:android="http://schemas.android.com/apk/res/android"\n    android:width="108dp" android:height="108dp"\n    android:viewportWidth="108" android:viewportHeight="108">\n` +
  `    <group android:translateX="${54 - CX}" android:translateY="${54 - CY}">\n` +
  PATHS.map((d) => `        <path android:fillColor="${colour}" android:pathData="${d}"/>\n`).join('') +
  `    </group>\n</vector>\n`;

const files = {
  'docs/design/logo/mark.svg': tile,
  'docs/design/logo/mark-square.svg': square,
  'site/public/logo.svg': tile,
  'phone/androidApp/src/main/res/drawable/ic_launcher_foreground.xml': vector('#FFF7931E'),
  'phone/androidApp/src/main/res/drawable/ic_launcher_mono.xml': vector('#FFFFFFFF'),
};
if (process.argv[1] && import.meta.url.endsWith(process.argv[1].split('/').pop())) {
  for (const [path, text] of Object.entries(files)) fs.writeFileSync(new URL(`../${path}`, import.meta.url), text);
  console.log(`logo: wrote ${Object.keys(files).length} files`);
}
