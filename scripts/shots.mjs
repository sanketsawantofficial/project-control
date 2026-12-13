// What the two picture scripts share: running a tool, and finding ImageMagick.
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";

/** Run a program; stop everything if it fails. */
export function run(command, args, cwd) {
  const done = spawnSync(command, args, { cwd, stdio: ["ignore", "inherit", "inherit"] });
  if (done.error) throw done.error;
  if (done.status !== 0) {
    console.error(`${command} stopped with code ${done.status}`);
    process.exit(done.status ?? 1);
  }
}

/** ImageMagick's convert (or magick, its newer name). */
export function convert() {
  for (const name of ["convert", "magick"]) {
    if (spawnSync(name, ["-version"], { stdio: "ignore" }).status === 0) return name;
  }
  console.error("ImageMagick's convert is needed to make the JPEG files.");
  process.exit(1);
}

/**
 * Pictures that catch surprises (plan 8.10): before a picture is replaced, how far the new
 * one is from the last (ImageMagick's compare, root-mean-square, 0 the same to 1 all
 * different). JPEG's own blur and a changed clock or version stay under NOISE, so only a real change is listed.
 */
const NOISE = 0.02;

export function makeChanges() {
  const tool = ["compare", "magick"].find((name) => spawnSync(name, ["-version"], { stdio: "ignore" }).status === 0);
  const changed = [];
  return {
    /** Call before writing `target` from `source`. */
    look(source, target, name) {
      if (!tool || !existsSync(target)) return changed.push([name, "new"]);
      const args = tool === "magick" ? ["compare"] : [];
      const done = spawnSync(tool, [...args, "-metric", "RMSE", target, source, "null:"], { encoding: "utf8" });
      const found = /\(([\d.e-]+)\)/.exec(done.stderr ?? "");
      if (!found) return changed.push([name, "a new size"]);
      const amount = Number(found[1]);
      if (amount > NOISE) changed.push([name, `${(amount * 100).toFixed(1)}% different`]);
    },
    /** One line per picture that changed, so a surprise is seen before release. */
    report() {
      if (changed.length === 0) return console.log("No picture changed.");
      console.log(`${changed.length} picture${changed.length === 1 ? "" : "s"} changed: look at ${changed.length === 1 ? "it" : "them"} before release`);
      for (const [name, how] of changed) console.log(`  ${name}: ${how}`);
    },
  };
}
