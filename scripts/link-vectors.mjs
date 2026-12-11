// Write tests/vectors/pairing.json: worked examples of the link's pairing number and
// sign-in proof (docs/rebuild-architecture.md, "The link"), from the spec alone.
//
//     node scripts/link-vectors.mjs
//
// Node's own crypto computes them, so the Rust PC app and the Kotlin phone app are each
// checked against an implementation that isn't theirs. tests/apps.test.mjs fails if the
// file and this script disagree.
import { createHash, createHmac } from "node:crypto";
import { writeFileSync } from "node:fs";
import { ROOT, isMain } from "./product.mjs";

export const VECTORS = `${ROOT}tests/vectors/pairing.json`;

const COMMIT_LABEL = Buffer.from("deck-pair-commit/1");
const CODE_LABEL = Buffer.from("deck-pair-code/1");
const AUTH_LABEL = "deck-auth/1";

const b64 = (data) => Buffer.from(data).toString("base64url");
const unb64 = (text) => Buffer.from(text, "base64url");
const sha256 = (...parts) => createHash("sha256").update(Buffer.concat(parts)).digest();

/** What the phone sends before it sees the PC's nonce. */
export const commit = (phoneNonce) => b64(sha256(COMMIT_LABEL, phoneNonce));

/** The six digits both screens show. */
export function code(fingerprint, phoneNonce, pcNonce) {
  const digest = sha256(CODE_LABEL, fingerprint, phoneNonce, pcNonce);
  return String(digest.readUInt32BE(0) % 1_000_000).padStart(6, "0");
}

/** How a paired phone signs in: the PC's challenge, signed with its secret. */
export function proof(secret, challenge, fingerprint) {
  const text = `${AUTH_LABEL}\n${challenge}\n${fingerprint}`;
  return b64(createHmac("sha256", unb64(secret)).update(text, "utf8").digest());
}

/** Fixed bytes for an example: easy to retype, never random. */
const bytes = (seed, count) => Buffer.from(Array.from({ length: count }, (_, i) => (seed * 37 + i * 11) % 256));

export function vectors() {
  const pairing = [];
  for (let seed = 1; seed <= 8; seed += 1) {
    const fingerprint = bytes(seed, 32);
    const phoneNonce = bytes(seed + 50, 16);
    const pcNonce = bytes(seed + 100, 16);
    pairing.push({
      fingerprint: b64(fingerprint),
      phoneNonce: b64(phoneNonce),
      pcNonce: b64(pcNonce),
      commit: commit(phoneNonce),
      code: code(fingerprint, phoneNonce, pcNonce),
    });
  }
  const signIn = [];
  for (let seed = 1; seed <= 4; seed += 1) {
    const secret = b64(bytes(seed + 150, 32));
    const challenge = b64(bytes(seed + 200, 16));
    const fingerprint = b64(bytes(seed, 32));
    signIn.push({ secret, challenge, fingerprint, proof: proof(secret, challenge, fingerprint) });
  }
  return {
    about:
      "The new link's pairing number and sign-in proof, worked out by " +
      "scripts/link-vectors.mjs from the spec in docs/rebuild-architecture.md. " +
      "All values are base64url without padding.",
    pairing,
    signIn,
  };
}

export const text = () => `${JSON.stringify(vectors(), null, 2)}\n`;

if (isMain(import.meta.url)) {
  writeFileSync(VECTORS, text());
  console.log("Wrote tests/vectors/pairing.json");
}
