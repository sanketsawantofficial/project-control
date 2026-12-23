// Version numbers as Semantic Versioning has them (docs/versions.md): MAJOR.MINOR.PATCH,
// and test versions before a release written 1.0.0-beta.1 (alpha, beta or rc, then a
// number). No imports, so product.mjs and the checks can both use it.

const STAGES = ["alpha", "beta", "rc"];

/** "1.2.3" as { core: [1, 2, 3], stage: null }, "1.0.0-beta.2" with stage "beta" and step 2. */
export function parse(version) {
  const found = String(version).trim().match(/^(\d+)\.(\d+)\.(\d+)(?:-(alpha|beta|rc)\.([1-9]\d?))?$/);
  if (!found) throw new Error(`"${version}" isn't a version like 1.2.3 or 1.0.0-beta.1`);
  const [, major, minor, patch, stage, step] = found;
  return { core: [major, minor, patch].map(Number), stage: stage ?? null, step: step ? Number(step) : 0 };
}

/** Below zero when a is older than b, zero when equal, above zero when newer.
 * A test version comes before its release: 1.0.0-beta.1 < 1.0.0-beta.2 < 1.0.0-rc.1 < 1.0.0. */
export function compare(a, b) {
  const [x, y] = [parse(a), parse(b)];
  for (let i = 0; i < 3; i += 1) if (x.core[i] !== y.core[i]) return x.core[i] - y.core[i];
  return rank(x) - rank(y);
}

/** Where a version stands among the test versions of the same number; a release is last. */
function rank({ stage, step }) {
  return stage ? STAGES.indexOf(stage) * 100 + step : 1000;
}

/** A version's place among the test versions of its number: beta.11 is 111, a release 1000. */
export const place = (version) => rank(parse(version));

/** Windows takes only four numbers for a file's version: the fourth is the test version's
 * place (alpha 1 to 99, beta 101 to 199, rc 201 to 299), 1000 for a release, so newer
 * is always higher. pc/app/build.rs does the same. */
export function fileVersion(version) {
  return [...parse(version).core, place(version)].join(".");
}

