// The Android release key's checks (scripts/release-key.mjs): what the tools say is read
// right, and a build with the wrong key, or none, is stopped in plain words.
import assert from "node:assert/strict";
import { test } from "node:test";
import { plain, problem, readList, signers } from "../scripts/release-key.mjs";
import { product } from "../scripts/product.mjs";
import { read } from "./lib.mjs";

const OURS = "71c3e8e002fd87e148d9cbb475335a9325feb55d271f4545e43ac84e1c8f8cce";
const TEST = "7b1d6d4c6828389834d988f390298c238095a422ec43b060c537f72d78c61974";
const colons = (digits) => digits.toUpperCase().match(/../g).join(":");

const LIST = `Keystore type: PKCS12
Alias name: te-14b8df3c-6225-4e80-8122-f2278519853c
Entry type: PrivateKeyEntry
Valid from: Wed Dec 23 17:08:11 UTC 2026 until: Sat Dec 23 17:08:11 UTC 2056
\t SHA1: B9:6E:16:45:22:B8:1F:0E:D8:1B:1B:42:8F:C2:CA:E7:BA:81:62:7C
\t SHA256: ${colons(OURS)}
`;

test("the key's own name, fingerprint and last day are read from keytool's list", () => {
  assert.deepEqual(readList(LIST), { alias: "te-14b8df3c-6225-4e80-8122-f2278519853c", cert: OURS, until: "Sat Dec 23 17:08:11 UTC 2056" });
  assert.throws(() => readList(LIST.replace("PrivateKeyEntry", "trustedCertEntry")), /no signing key/);
  assert.throws(() => readList(""), /no signing key/);
});

test("who signed an app is read from both tools' words, each signer once", () => {
  assert.deepEqual(signers(`Signer #1 certificate SHA-256 digest: ${OURS}\nSigner #1 certificate SHA-1 digest: 1234`), [OURS]);
  assert.deepEqual(signers(`\t SHA256: ${colons(OURS)}\n\t SHA256: ${colons(OURS)}`), [OURS]);
  assert.deepEqual(signers("DOES NOT VERIFY"), []);
});

test("a fingerprint is the same with or without colons, and anything else is none", () => {
  assert.equal(plain(colons(OURS)), OURS);
  assert.equal(plain("AB:CD"), "");
  assert.equal(plain(undefined), "");
});

test("no key is fine until the app was released with one; then the wrong key, or none, stops", () => {
  assert.equal(problem({ cert: "", pinned: "", test: TEST }), null);
  assert.equal(problem({ cert: OURS, pinned: "", test: TEST }), null);
  assert.equal(problem({ cert: OURS, pinned: OURS, test: TEST }), null);
  assert.match(problem({ cert: "", pinned: OURS, test: TEST }), /missing from GitHub's secrets/);
  assert.match(problem({ cert: TEST, pinned: "", test: TEST }), /public test key/);
  assert.match(problem({ cert: OURS.replace("7", "8"), pinned: OURS, test: TEST }), /not the key the app was released with/);
});

test("ANDROID_CERT is empty or a whole fingerprint, never the test key's", () => {
  const cert = product("ANDROID_CERT");
  assert.ok(cert === "" || plain(cert) === cert, "write it as 64 small letters and digits");
  assert.notEqual(cert, TEST);
});

test("the owner's steps name the secrets the build reads", () => {
  const [steps, build] = [read("docs", "release-key.md"), read(".github", "workflows", "builds.yml")];
  for (const name of ["RELEASE_KEYSTORE_BASE64", "RELEASE_KEY_PASSWORD"]) {
    assert.ok(steps.includes(`\`${name}\``) && build.includes(`secrets.${name}`), name);
  }
});
