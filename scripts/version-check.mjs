// Version numbers (docs/versions.md): Semantic Versioning, MAJOR.MINOR.PATCH, with test
// versions before a release written 1.0.0-beta.1 (alpha, beta or rc, then a number).
// Every update to main raises the version, and a version is never used twice.
//
// Run by .github/workflows/version.yml on each pull request to main, with product.toml
// as it is on main as its argument. Exits 1, with the reason, if this branch's version
// isn't higher, or docs/changelog.md has no entry for it. A change to the website alone
// keeps the version: the apps are the same, so nobody is told to update (CHANGED holds the
// changed files, one to a line).
import { readFileSync } from "node:fs";
import { ROOT, isMain, product } from "./product.mjs";
import { entries } from "./changelog.mjs";

export { compare, fileVersion, parse } from "./semver.mjs";
import { compare } from "./semver.mjs";

/** VERSION in product.toml text (or __version__ in the first app's file, on an older main). */
export function versionIn(text) {
  const found = text.match(/^(?:VERSION|__version__) = "([^"]+)"/m);
  if (!found) throw new Error("No VERSION in product.toml");
  return found[1];
}

/** True when a change touches the website and its papers alone, nothing the apps are built from. */
export function websiteAlone(files) {
  return files.some((file) => file.startsWith("site/")) && files.every((file) => /^(site|docs|tests|scripts|\.github)\/|^netlify\.toml$/.test(file));
}

/** The check: 0 when this branch's version is higher than main's and has its own entry
 * in the changelog, else 1. */
export function check(onMain, here = product("VERSION"), say = console.log, changelog = readFileSync(`${ROOT}docs/changelog.md`, "utf8")) {
  if (compare(here, onMain) <= 0) {
    say(
      `The version is ${here}, and main already has ${onMain}. Raise it in product.toml ` +
        "(docs/versions.md): the last number for fixes, the middle one for new features, " +
        "or the next test version, like 1.0.0-beta.1 to 1.0.0-beta.2.",
    );
    return 1;
  }
  if (!entries(changelog).some((entry) => entry.version === here)) {
    say(`docs/changelog.md has no entry for ${here}: rename Unreleased to "${here} · ${today()}".`);
    return 1;
  }
  say(`Version ${onMain} -> ${here}`);
  return 0;
}

function today() {
  const months = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
  const now = new Date();
  return `${now.getUTCDate()} ${months[now.getUTCMonth()]} ${now.getUTCFullYear()}`;
}

if (isMain(import.meta.url)) {
  // Main's version, or main's product.toml as text
  const given = (process.argv[2] ?? "0.0.0").trim();
  let onMain;
  try {
    onMain = parse(given) && given;
  } catch {
    onMain = versionIn(given);
  }
  const changed = (process.env.CHANGED ?? "").split("\n").filter(Boolean);
  if (product("VERSION") === onMain && websiteAlone(changed)) {
    console.log(`Only the website changes: the version stays ${onMain}`);
    process.exit(0);
  }
  process.exit(check(onMain));
}
