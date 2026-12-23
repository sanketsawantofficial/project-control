// The PC app laid out as a Microsoft Store package (docs/stores/microsoft-store.md): the
// program, its icons and pc/store/AppxManifest.xml with the words filled in. GitHub's
// Windows computer then packs the folder with Microsoft's own tools (store-package.ps1).
//
//     node scripts/store-package.mjs <folder with deck-app.exe> <new folder>
//     node scripts/store-package.mjs version
//
// STORE_IDENTITY and STORE_PUBLISHER in product.toml come from Partner Center once the
// name is reserved there. Empty: a test identity, good for trying the package on a PC and
// refused by the store.
import { cpSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ROOT, isMain, product } from "./product.mjs";
import { parse, place } from "./semver.mjs";

export const TEST_IDENTITY = { identity: "Imarjja.TestOnly", publisherId: "CN=Test only" };

/** The version as the store takes it: three numbers and a 0, with a whole first number.
 * A test version's place goes into the third, so newer is always higher:
 * 1.0.0-beta.11 is 1.0.111.0, 1.0.0 is 1.0.1000.0 and 1.0.1 is 1.0.2001.0. */
export function storeVersion(version) {
  const { core: [major, minor, patch] } = parse(version);
  const third = patch * 1001 + place(version);
  if (major < 1 || third > 65535) throw new Error(`The store can't take version ${version}`);
  return `${major}.${minor}.${third}.0`;
}

const escaped = (text) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

/** The manifest with every {{WORD}} filled in; a word nobody gave is an error. */
export function fill(template, words) {
  return template.replace(/\{\{(\w+)\}\}/g, (_, name) => {
    if (words[name] === undefined) throw new Error(`Nothing to put in {{${name}}}`);
    return escaped(String(words[name]));
  });
}

/** The ports the phone's link listens on, from the code that opens them. */
export function linkPorts(source) {
  const number = (name) => Number(source.match(new RegExp(`pub const ${name}: u16 = (\\d+);`))?.[1]);
  const [first, tries] = [number("LINK_PORT"), number("PORT_TRIES")];
  if (!first || !tries) throw new Error("LINK_PORT and PORT_TRIES aren't in pc/link/src/server.rs");
  return { first, last: first + tries - 1 };
}

export function words() {
  const ports = linkPorts(readFileSync(join(ROOT, "pc/link/src/server.rs"), "utf8"));
  return {
    IDENTITY: product("STORE_IDENTITY") || TEST_IDENTITY.identity,
    PUBLISHER_ID: product("STORE_PUBLISHER") || TEST_IDENTITY.publisherId,
    VERSION: storeVersion(product("VERSION")),
    NAME: product("APP_NAME"),
    PUBLISHER: product("PUBLISHER"),
    ABOUT: "Your Android phone as a control deck for your PC",
    PORT_FIRST: ports.first,
    PORT_LAST: ports.last,
  };
}

function layOut(program, folder) {
  mkdirSync(folder, { recursive: true });
  cpSync(join(ROOT, "pc/store/Assets"), join(folder, "Assets"), { recursive: true });
  cpSync(join(program, "deck-app.exe"), join(folder, "deck-app.exe"));
  const filled = words();
  writeFileSync(join(folder, "AppxManifest.xml"), fill(readFileSync(join(ROOT, "pc/store/AppxManifest.xml"), "utf8"), filled));
  console.log(`${filled.IDENTITY} ${filled.VERSION} by ${filled.PUBLISHER_ID}`);
  if (filled.IDENTITY === TEST_IDENTITY.identity) console.log("A test identity: fine to try, refused by the store until STORE_IDENTITY and STORE_PUBLISHER are in product.toml");
}

if (isMain(import.meta.url)) {
  const [first, folder] = process.argv.slice(2);
  if (first === "version") console.log(storeVersion(product("VERSION")));
  else if (first && folder) layOut(first, folder);
  else {
    console.error("say: <folder with deck-app.exe> <new folder>, or version");
    process.exit(1);
  }
}
