// Every update to main raises the version: at least the last number (0.1.0 -> 0.1.1).
//
// Run by .github/workflows/version.yml on each pull request to main, with product.toml
// as it is on main as its argument. Exits 1, with the reason, if this branch's version
// isn't higher.
import { isMain, product } from "./product.mjs";

/** "1.2.3" as [1, 2, 3]. */
export function parse(version) {
  const found = String(version).trim().match(/^(\d+)\.(\d+)\.(\d+)$/);
  if (!found) throw new Error(`"${version}" isn't a version like 1.2.3`);
  return found.slice(1).map(Number);
}

/** Below zero when a is older than b, zero when equal, above zero when newer. */
export function compare(a, b) {
  const [x, y] = [parse(a), parse(b)];
  for (let i = 0; i < 3; i += 1) if (x[i] !== y[i]) return x[i] - y[i];
  return 0;
}

/** VERSION in product.toml text (or __version__ in the first app's file, on an older main). */
export function versionIn(text) {
  const found = text.match(/^(?:VERSION|__version__) = "([^"]+)"/m);
  if (!found) throw new Error("No VERSION in product.toml");
  return found[1];
}

/** The check: 0 when this branch's version is higher than main's, else 1. */
export function check(onMain, here = product("VERSION"), say = console.log) {
  if (compare(here, onMain) <= 0) {
    say(
      `The version is ${here}, and main already has ${onMain}. Raise it in product.toml: ` +
        "at least the last number for a fix, the middle one for new features.",
    );
    return 1;
  }
  say(`Version ${onMain} -> ${here}`);
  return 0;
}

if (isMain(import.meta.url)) {
  // Main's version, or main's product.toml as text
  const given = (process.argv[2] ?? "0.0.0").trim();
  const onMain = /^\d+\.\d+\.\d+$/.test(given) ? given : versionIn(given);
  process.exit(check(onMain));
}
