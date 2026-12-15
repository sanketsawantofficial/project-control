// The product's name, version and file-name slug from product.toml, for the builds.
//
//     node scripts/product.mjs name|version|file-version|slug|publisher
import { readFileSync, realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { fileVersion } from "./semver.mjs";

export const ROOT = fileURLToPath(new URL("..", import.meta.url));

/** True when this file is the script being run, not imported. Paths are compared
 * case-blind on Windows, where the build machine may spell the drive "c:" or "C:". */
export function isMain(url) {
  if (!process.argv[1]) return false;
  const same = (p) => (process.platform === "win32" ? realpathSync(p).toLowerCase() : realpathSync(p));
  return same(process.argv[1]) === same(fileURLToPath(url));
}

/** A `KEY = "value"` line of product.toml. */
export function product(key, text = readFileSync(`${ROOT}product.toml`, "utf8")) {
  const found = text.match(new RegExp(`^${key} = "([^"]*)"`, "m"));
  if (!found) throw new Error(`No ${key} in product.toml`);
  return found[1];
}

/** The name as it goes in file names: "Some Name" -> "Some-Name". */
export function slug(name = product("APP_NAME")) {
  return name.replace(/[^A-Za-z0-9]+/g, "-").replace(/^-+|-+$/g, "");
}

if (isMain(import.meta.url)) {
  const answers = {
    name: () => product("APP_NAME"),
    version: () => product("VERSION"),
    // Windows' four numbers for the version (scripts/semver.mjs)
    "file-version": () => fileVersion(product("VERSION")),
    slug: () => slug(),
    publisher: () => product("PUBLISHER"),
  };
  const what = process.argv[2] ?? "";
  if (!(what in answers)) {
    console.error("say: name, version, file-version, slug or publisher");
    process.exit(1);
  }
  console.log(answers[what]());
}
