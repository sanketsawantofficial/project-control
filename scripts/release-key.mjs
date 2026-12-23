// Our own Android release key (docs/release-key.md): opened from GitHub's secrets for a
// build, and checked on what the build made. The key itself never touches the repository.
//
//     node scripts/release-key.mjs open release.p12    the key from the secrets, ready for Gradle
//     node scripts/release-key.mjs signed app.apk …    who signed these files, and is it right
//
// ANDROID_CERT in product.toml is the certificate's fingerprint, which is public. Empty:
// no key of our own yet, so the test key signs. Filled in: a build with any other key, or
// with none, stops, because phones would refuse its update.
import { execFileSync } from "node:child_process";
import { appendFileSync, existsSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ROOT, isMain, product } from "./product.mjs";

const TEST_KEY = "phone/test-signing.p12";

/** A fingerprint in one spelling: 64 small letters and digits, or "" when it isn't one. */
export function plain(fingerprint) {
  const digits = String(fingerprint ?? "").replace(/[^0-9a-f]/gi, "").toLowerCase();
  return digits.length === 64 ? digits : "";
}

/** What `keytool -list -v` says of the first key in a file: its name, fingerprint and last day. */
export function readList(text) {
  const alias = text.match(/^Alias name: (.+)$/m)?.[1].trim() ?? "";
  const cert = plain(text.match(/SHA-?256: ([0-9A-F:]{95})/i)?.[1]);
  const until = text.match(/until: (.+)$/m)?.[1].trim() ?? "";
  if (!alias || !cert || !/PrivateKeyEntry/.test(text)) throw new Error("There is no signing key in that file. Make it again with docs/release-key.md");
  return { alias, cert, until };
}

/** The fingerprints of everyone who signed an app, from apksigner's or keytool's words. */
export function signers(text) {
  const found = [...text.matchAll(/certificate SHA-256 digest: ([0-9a-f]{64})|SHA-?256: ([0-9A-F:]{95})/gi)];
  return [...new Set(found.map((m) => plain(m[1] ?? m[2])))];
}

/** What's wrong with the key a build is about to use, in plain words, or null. */
export function problem({ cert, pinned, test }) {
  if (cert && cert === test) return "The release key is the public test key. Make your own with docs/release-key.md";
  if (pinned && !cert) return "The release key is missing from GitHub's secrets, and phones have the app signed with it. Add RELEASE_KEYSTORE_BASE64 and RELEASE_KEY_PASSWORD again (docs/release-key.md)";
  if (pinned && cert !== pinned) return "This is not the key the app was released with (ANDROID_CERT in product.toml). Phones would refuse the update";
  return null;
}

const keytool = (...args) => execFileSync("keytool", ["-J-Duser.language=en", ...args], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });

function testCert() {
  return readList(keytool("-list", "-v", "-keystore", join(ROOT, TEST_KEY), "-storetype", "PKCS12", "-storepass", "test-builds-only")).cert;
}

/** keytool on the owner's file; the password is read from the environment, never printed. */
function readKey(file) {
  try {
    return readList(keytool("-list", "-v", "-keystore", file, "-storetype", "PKCS12", "-storepass:env", "RELEASE_KEY_PASSWORD"));
  } catch (error) {
    if (/password was incorrect|mac verify|keystore password/i.test(String(error.stdout ?? ""))) {
      throw new Error("RELEASE_KEY_PASSWORD doesn't open the key. Type it into the secret again");
    }
    if (error.stdout !== undefined) throw new Error("RELEASE_KEYSTORE_BASE64 isn't a key file. Copy it again with step 2 of docs/release-key.md");
    throw error;
  }
}

function open(file) {
  const secret = (process.env.KEYSTORE_BASE64 ?? "").replace(/\s/g, "");
  const pinned = plain(product("ANDROID_CERT"));
  if (!secret) {
    const wrong = problem({ cert: "", pinned, test: "" });
    if (wrong) throw new Error(wrong);
    return console.log("Release key: none yet, the test key signs this build");
  }
  if (!process.env.RELEASE_KEY_PASSWORD) throw new Error("RELEASE_KEY_PASSWORD is missing from GitHub's secrets (docs/release-key.md)");
  writeFileSync(file, Buffer.from(secret, "base64"), { mode: 0o600 });
  const key = readKey(file);
  const wrong = problem({ cert: key.cert, pinned, test: testCert() });
  if (wrong) throw new Error(wrong);
  if (process.env.GITHUB_ENV) appendFileSync(process.env.GITHUB_ENV, `RELEASE_KEYSTORE=${file}\nRELEASE_KEY_ALIAS=${key.alias}\nRELEASE_CERT=${key.cert}\n`);
  console.log(`Release key: yes\nGood until: ${key.until}\nIts fingerprint, for ANDROID_CERT in product.toml (public, not a secret):\n${key.cert}`);
}

function apksigner() {
  const tools = join(process.env.ANDROID_HOME ?? "", "build-tools");
  const newest = existsSync(tools) ? readdirSync(tools).sort((a, b) => parseInt(a) - parseInt(b)).at(-1) : null;
  if (!newest) throw new Error("Android's build tools aren't here: set ANDROID_HOME");
  return join(tools, newest, "apksigner");
}

/** An APK is read by Android's own checker, a bundle for Google Play by Java's. */
const whoSigned = (file) =>
  signers(file.endsWith(".aab") ? keytool("-printcert", "-jarfile", file) : execFileSync(apksigner(), ["verify", "--print-certs", file], { encoding: "utf8" }));

function signed(files) {
  const wanted = plain(process.env.RELEASE_CERT) || plain(product("ANDROID_CERT")) || testCert();
  for (const file of files) {
    const found = whoSigned(file);
    if (found.length !== 1 || found[0] !== wanted) throw new Error(`${file} is signed with ${found.join(", ") || "nothing"}, not ${wanted}`);
    console.log(`${file}: signed as it should be`);
  }
}

if (isMain(import.meta.url)) {
  const [what, ...files] = process.argv.slice(2);
  try {
    if (what === "open" && files.length === 1) open(files[0]);
    else if (what === "signed" && files.length) signed(files);
    else throw new Error("say: open <file>, or signed <app files>");
  } catch (error) {
    console.error(error.message);
    process.exit(1);
  }
}
