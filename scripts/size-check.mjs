// Size checked every build (plan 8.13): the phone app, the watch app and the Windows setup may not grow
// more than 10% past the last published build, so a slow creep is caught early.
//
//     node scripts/size-check.mjs dist/out previous-release.json
//
// previous-release.json is GitHub's answer for the last release (its `assets`, each with a
// name and a size). With none (a first build), it only prints the sizes.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

export const GROWTH = 1.1;

/** Which download a file is: "android", "watch", "setup", or null for the rest. */
export const kindOf = (name) =>
  /-android-.*\.apk$/.test(name) ? "android" : /-watch-.*\.apk$/.test(name) ? "watch" : /-setup-.*\.exe$/.test(name) ? "setup" : null;

/** The sizes by kind, from a list of {name, size}. */
export function sizes(files) {
  const found = {};
  for (const { name, size } of files) {
    const kind = kindOf(name);
    if (kind) found[kind] = size;
  }
  return found;
}

/** The problems: one line per download that grew past GROWTH. */
export function tooBig(now, before) {
  return Object.entries(now)
    .filter(([kind, size]) => before[kind] && size > before[kind] * GROWTH)
    .map(([kind, size]) => `${kind}: ${mb(size)} is more than 10% over the last build's ${mb(before[kind])}`);
}

const mb = (bytes) => `${(bytes / 1048576).toFixed(1)} MB`;

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [folder, previous] = process.argv.slice(2);
  const now = sizes(readdirSync(folder).map((name) => ({ name, size: statSync(join(folder, name)).size })));
  let before = {};
  try {
    before = sizes(JSON.parse(readFileSync(previous, "utf8")).assets ?? []);
  } catch {
    console.log("No last build to compare with");
  }
  for (const [kind, size] of Object.entries(now)) console.log(`${kind}: ${mb(size)}${before[kind] ? ` (last build ${mb(before[kind])})` : ""}`);
  const problems = tooBig(now, before);
  for (const line of problems) console.error(line);
  process.exit(problems.length ? 1 : 0);
}
