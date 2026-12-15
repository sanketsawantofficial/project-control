// Runs every check in the repo and prints one line per step. A step's full output goes to
// a log file; only a failing step prints its last lines. This keeps a run short to read.
//
//   node scripts/check-all.mjs            every step
//   node scripts/check-all.mjs --changed  only the steps for files changed since develop
//   node scripts/check-all.mjs pc site    only the named parts (repo, pc, phone, site)
import { spawnSync } from "node:child_process";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { ROOT, isMain } from "./product.mjs";

const isWin = process.platform === "win32";

/** Each part: the folders whose changes need it, and its commands. */
export const PARTS = {
  repo: {
    paths: [""],
    steps: [["npm test", "npm", ["test"], "."]],
  },
  pc: {
    paths: ["pc/", "product.toml", "tests/vectors/"],
    steps: [
      ["cargo fmt", "cargo", ["fmt", "--check"], "pc"],
      ["cargo clippy", "cargo", ["clippy", "--all-targets", "--", "-D", "warnings"], "pc"],
      ["cargo test", "cargo", ["test"], "pc"],
      // The libraries' licences (plan 8.18): pc/deny.toml lists the ones allowed. GitHub
      // also checks the security list; here it needs no internet
      ["cargo deny", "cargo", ["deny", "--log-level", "error", "check", "licenses", "bans", "sources"], "pc", "cargo-deny"],
    ],
  },
  phone: {
    paths: ["phone/", "product.toml", "tests/vectors/"],
    steps: [["gradle", "gradle", ["-p", "phone", ":shared:jvmTest", ":androidApp:assembleRelease", ":wearApp:assembleRelease", "-q"], "."]],
  },
  site: {
    paths: ["site/", "docs/", "product.toml"],
    steps: [
      ["site check", "npm", ["run", "check"], "site"],
      ["site build", "npm", ["run", "build"], "site"],
    ],
  },
};

/** The parts a list of changed files needs. The repo's own checks always run. */
export function partsFor(files) {
  const need = new Set(["repo"]);
  for (const [name, part] of Object.entries(PARTS)) {
    if (name === "repo") continue;
    if (files.some((f) => part.paths.some((p) => f.startsWith(p)))) need.add(name);
  }
  return [...need];
}

function changedFiles() {
  const base = spawnSync("git", ["merge-base", "HEAD", "origin/develop"], { cwd: ROOT, encoding: "utf8" });
  const from = base.status === 0 ? base.stdout.trim() : "HEAD";
  const lists = [
    ["diff", "--name-only", from],
    ["ls-files", "--others", "--exclude-standard"],
  ].map((args) => spawnSync("git", args, { cwd: ROOT, encoding: "utf8" }).stdout ?? "");
  return lists.join("\n").split("\n").filter(Boolean);
}

/** Whether a program is on this computer, for a step that needs one besides its command. */
function has(program) {
  const found = spawnSync(isWin ? "where" : "which", [program], { encoding: "utf8" });
  return found.status === 0;
}

function run(label, command, args, cwd, needs, logs) {
  if (logs === undefined) [needs, logs] = [undefined, needs];
  if (needs && !has(needs)) {
    console.log(`skip ${label.padEnd(13)}      ${needs} is not installed: cargo install --locked ${needs}`);
    return true;
  }
  const start = Date.now();
  // The site's download step asks GitHub for the release; a session token here is the
  // wrong one, so it runs as on a fresh computer and falls back to the placeholder build.
  const env = { ...process.env, GITHUB_TOKEN: "" };
  const done = spawnSync(command, args, { cwd: join(ROOT, cwd), env, encoding: "utf8", shell: isWin, maxBuffer: 1 << 28 });
  const output = `${done.stdout ?? ""}${done.stderr ?? ""}${done.error ? String(done.error) : ""}`;
  const log = join(logs, `${label.replace(/\W+/g, "-")}.log`);
  writeFileSync(log, output);
  const seconds = Math.round((Date.now() - start) / 1000);
  const ok = done.status === 0;
  console.log(`${ok ? "ok  " : "FAIL"} ${label.padEnd(13)} ${String(seconds).padStart(4)} s`);
  if (!ok) {
    console.log(output.trim().split("\n").slice(-30).map((l) => `     | ${l}`).join("\n"));
    console.log(`     full log: ${log}`);
  }
  return ok;
}

if (isMain(import.meta.url)) {
  const args = process.argv.slice(2);
  let names = args.filter((a) => !a.startsWith("--"));
  if (args.includes("--changed")) names = partsFor(changedFiles());
  if (names.length === 0) names = Object.keys(PARTS);
  const unknown = names.filter((n) => !PARTS[n]);
  if (unknown.length) {
    console.error(`Unknown part: ${unknown.join(", ")}. Parts: ${Object.keys(PARTS).join(", ")}`);
    process.exit(2);
  }
  const logs = mkdtempSync(join(tmpdir(), "checks-"));
  console.log(`Checking: ${names.join(", ")}`);
  let failed = 0;
  for (const name of names) for (const step of PARTS[name].steps) if (!run(...step, logs)) failed++;
  console.log(failed ? `${failed} step(s) failed.` : "All checks pass.");
  process.exit(failed ? 1 : 0);
}
