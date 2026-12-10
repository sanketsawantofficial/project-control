// What the two picture scripts share: running a tool, and finding ImageMagick.
import { spawnSync } from "node:child_process";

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
