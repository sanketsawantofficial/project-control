// The KreZ mark (plan 4.12, owner 11 Dec): a chunky, blocky KZ built from squares, like a
// streaming platform's badge, pixel orange on a black tile (owner, 11 Dec), drawn from scratch on a 64-unit grid. Writes the SVG
// sources and the Android icon vectors; the PNG and .ico files are rendered from
// the SVGs (docs/design/logo/README.md). The PC window draws the same paths
// (pc/app/ui/parts.slint, Mark) and so does the phone (ui/Mark.kt).
import fs from 'node:fs';

export const PATHS = [
  // A 10 by 7 pixel KZ, 5 units a pixel: the K (4 wide) and the Z with a stepped diagonal
  'M7 15h5v5h-5z', 'M22 15h5v5h-5z', 'M32 15h25v5h-25z', 'M7 20h5v5h-5z',
  'M22 20h5v5h-5z', 'M52 20h5v5h-5z', 'M7 25h5v5h-5z', 'M17 25h5v5h-5z',
  'M47 25h5v5h-5z', 'M7 30h10v5h-10z', 'M42 30h5v5h-5z', 'M7 35h5v5h-5z',
  'M17 35h5v5h-5z', 'M37 35h5v5h-5z', 'M7 40h5v5h-5z', 'M22 40h5v5h-5z',
  'M32 40h5v5h-5z', 'M7 45h5v5h-5z', 'M22 45h5v5h-5z', 'M32 45h25v5h-25z',
];
const INK = '#FF6A1A', TILE = '#0C0C0E';
// The glyph spans 7..57 by 15..50; this centres it.
const CX = 32, CY = 32.5;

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
  'phone/androidApp/src/main/res/drawable/ic_launcher_foreground.xml': vector('#FFFF6A1A'),
  'phone/androidApp/src/main/res/drawable/ic_launcher_mono.xml': vector('#FFFFFFFF'),
};
if (process.argv[1] && import.meta.url.endsWith(process.argv[1].split('/').pop())) {
  for (const [path, text] of Object.entries(files)) fs.writeFileSync(new URL(`../${path}`, import.meta.url), text);
  console.log(`logo: wrote ${Object.keys(files).length} files`);
}
