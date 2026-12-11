// Sends the work in hand into develop in one go: checks what changed, commits it on a new
// branch, pushes, opens the pull request, merges it, and returns to an up-to-date develop
// with the branch deleted. Stops at the first step that fails, and says which.
//
//   node scripts/ship.mjs <branch> "<title>" "<what changed, in plain words>"
//
// The branch is named for what it holds (feature/…, module/…, theme/…; CLAUDE.md).
// Lines added to every commit and pull request (for example who made it) are read from
// .git/info/ship-commit and .git/info/ship-pr if they exist; .git is never committed.
// Needs git and the GitHub CLI (gh). Into main only by hand, when the owner asks.
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { ROOT, isMain } from "./product.mjs";

const REPO = "sanketsawantofficial/project-control";
const BASE = "develop";

function sh(command, args, { quiet = false, input } = {}) {
  const done = spawnSync(command, args, { cwd: ROOT, encoding: "utf8", input, shell: process.platform === "win32" });
  if (done.status !== 0) {
    const said = `${done.stdout ?? ""}${done.stderr ?? ""}`.trim().split("\n").slice(-15).join("\n");
    throw new Error(`${command} ${args.slice(0, 3).join(" ")} failed:\n${said}`);
  }
  if (!quiet && done.stdout.trim()) console.log(done.stdout.trim());
  return done.stdout.trim();
}

function extra(name) {
  const file = join(ROOT, ".git", "info", name);
  return existsSync(file) ? `\n\n${readFileSync(file, "utf8").trim()}` : "";
}

/** A branch name the rules allow. */
export function goodBranch(name) {
  return /^(feature|module|theme)\/[a-z0-9][a-z0-9-]*$/.test(name);
}

function step(label, work) {
  process.stdout.write(`${label}… `);
  const answer = work();
  console.log("done");
  return answer;
}

function ship(branch, title, body) {
  if (!goodBranch(branch)) throw new Error(`Name the branch feature/…, module/… or theme/… (lower case, dashes): ${branch}`);
  if (!sh("git", ["status", "--porcelain"], { quiet: true })) throw new Error("Nothing to ship: no changes.");
  const here = sh("git", ["branch", "--show-current"], { quiet: true });
  if (here !== BASE && here !== branch) throw new Error(`Start from ${BASE} (now on ${here}).`);

  const check = spawnSync(process.execPath, [join(ROOT, "scripts", "check-all.mjs"), "--changed"], { cwd: ROOT, stdio: "inherit" });
  if (check.status !== 0) throw new Error("Checks failed: nothing was committed.");

  if (here === BASE) sh("git", ["checkout", "-q", "-b", branch]);
  step("Commit", () => {
    sh("git", ["add", "-A"]);
    sh("git", ["commit", "-q", "-F", "-"], { input: `${title}\n\n${body}${extra("ship-commit")}\n` });
  });
  step("Push", () => {
    for (let tries = 1; ; tries++) {
      try {
        return sh("git", ["push", "-q", "-u", "origin", branch], { quiet: true });
      } catch (error) {
        if (tries === 4) throw error;
        spawnSync(process.platform === "win32" ? "timeout" : "sleep", [String(2 ** tries)]);
      }
    }
  });
  const number = step("Pull request", () =>
    sh("gh", ["api", `repos/${REPO}/pulls`, "-f", `title=${title}`, "-f", `head=${branch}`, "-f", `base=${BASE}`, "-f", `body=${body}${extra("ship-pr")}`, "--jq", ".number"], { quiet: true }),
  );
  // GitHub needs a moment to work out whether a new pull request merges: until then it
  // answers "Base branch was modified" (or 405), so wait and try again
  step(`Merge #${number}`, () => {
    for (let tries = 1; ; tries++) {
      try {
        return sh("gh", ["api", "-X", "PUT", `repos/${REPO}/pulls/${number}/merge`, "-f", "merge_method=merge", "--jq", ".merged"], { quiet: true });
      } catch (error) {
        if (tries === 5 || !/Base branch was modified|405|not mergeable/i.test(error.message)) throw error;
        spawnSync(process.platform === "win32" ? "timeout" : "sleep", [String(2 * tries)]);
      }
    }
  });
  step("Back to develop", () => {
    sh("git", ["checkout", "-q", BASE]);
    sh("git", ["pull", "-q", "origin", BASE]);
    sh("git", ["branch", "-q", "-D", branch]);
  });
  console.log(`Shipped: https://github.com/${REPO}/pull/${number}`);
}

if (isMain(import.meta.url)) {
  const [branch, title, body] = process.argv.slice(2);
  if (!branch || !title || !body) {
    console.error('Use: node scripts/ship.mjs <branch> "<title>" "<what changed>"');
    process.exit(2);
  }
  try {
    ship(branch, title, body);
  } catch (error) {
    console.error(`\nStopped: ${error.message}`);
    process.exit(1);
  }
}
