// Pictures of the phone app's screens for the website and the help pages.
//
// Draws the app's own Compose screens on this computer (the jvm test
// phone/shared/src/jvmTest/.../shots/PhoneShots.kt, with Skia's Linux library) and keeps
// them as JPEG files in site/public/img/, under the names the pages use. The small-phone
// pictures (360 x 640, each key size) and the watch (watch-*) go to docs/design/phone/.
// Needs Gradle 9.9.1, Java and ImageMagick's `convert`.
//
//     npm run phone-shots
import { existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { convert, makeChanges, run } from "./shots.mjs";
import { ROOT } from "./product.mjs";

const SITE = join(ROOT, "site", "public", "img");
const STUDIO = join(ROOT, "docs", "design", "phone");
const PINNED = "/opt/gradle-9.9.1/bin/gradle";
const GRADLE = existsSync(PINNED) ? PINNED : "gradle";
// The picture the test draws, then the website's file name
export const FOR_SITE = [
  ["phone-pair", "pair"],
  ["phone-deck", "deck"],
  ["phone-guard", "mic-guard"],
  ["phone-chat", "chat"],
  ["phone-panic", "panic"],
  ["phone-check", "check"],
  ["phone-list", "list"],
  ["phone-sounds", "sounds"],
  ["phone-look", "look"],
  ["phone-levels", "levels"],
  ["phone-focus", "focus"],
  ["phone-plan", "plan"],
  ["phone-meetings", "meetings"],
  ["phone-work", "work"],
  ["phone-vertical", "vertical"],
  ["phone-hindi", "hindi"],
  ["phone-preview", "pictures"],
];

const tool = convert();
const folder = mkdtempSync(join(tmpdir(), "phone-shots-"));
const changes = makeChanges();
const jpeg = (source, target) => {
  changes.look(source, target, target.slice(ROOT.length + 1));
  run(tool, [source, "-strip", "-quality", "82", target]);
};
try {
  run(GRADLE, ["-q", "-p", join(ROOT, "phone"), ":shared:jvmTest", "--tests", "*PhoneShots*", "--rerun", `-Ddeck.shots=${folder}`]);
  for (const [name, siteName] of FOR_SITE) {
    jpeg(join(folder, `${name}.png`), join(SITE, `${siteName}.jpg`));
    console.log(`site/public/img/${siteName}.jpg`);
  }
  mkdirSync(STUDIO, { recursive: true });
  for (const picture of readdirSync(folder).filter((n) => (n.startsWith("small-") || n.startsWith("watch-")) && n.endsWith(".png")).sort()) {
    const stem = picture.slice(0, -4);
    jpeg(join(folder, picture), join(STUDIO, `${stem}.jpg`));
    console.log(`docs/design/phone/${stem}.jpg`);
    // The home page's phone on its side (plan 6.35): the real deck, never a mock-up
    if (stem === "small-dock-side") {
      jpeg(join(folder, picture), join(SITE, "deck-side.jpg"));
      console.log("site/public/img/deck-side.jpg");
    }
  }
  changes.report();
} finally {
  rmSync(folder, { recursive: true, force: true });
}
