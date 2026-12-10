// What the checks share: where things are, reading files, walking our own files.
import { readFileSync, readdirSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { ROOT as ROOT_URL } from "../scripts/product.mjs";

export const ROOT = ROOT_URL.endsWith(sep) ? ROOT_URL.slice(0, -1) : ROOT_URL;
export const DOCS = join(ROOT, "docs");
export const read = (...parts) => readFileSync(join(ROOT, ...parts), "utf8");
export const rel = (path) => relative(ROOT, path).split(sep).join("/");

// What builds write or download (gitignored), never what anyone types
const BUILD_FOLDERS = new Set(["build", "dist", "node_modules", "target"]);
const BUILT_PATHS = new Set([join(ROOT, "site", "public", "s"), join(ROOT, "site", "public", "downloads")]);

/** A file-name pattern with * as a wildcard, as a test. */
const matcher = (pattern) => new RegExp(`^${pattern.replace(/[.+^${}()|[\]\\]/g, "\\$&").replace(/\*/g, ".*")}$`);

let everyFile;

/** Every file of ours, walked once: no hidden folders (.git) and no builds. */
function allFiles() {
  if (everyFile) return everyFile;
  everyFile = [];
  const walk = (folder) => {
    for (const entry of readdirSync(folder, { withFileTypes: true })) {
      const path = join(folder, entry.name);
      if (entry.isDirectory()) {
        if (!entry.name.startsWith(".") && !BUILD_FOLDERS.has(entry.name) && !BUILT_PATHS.has(path)) walk(path);
      } else {
        everyFile.push(path);
      }
    }
  };
  walk(ROOT);
  everyFile.sort();
  return everyFile;
}

/** Our files whose name matches a pattern (* is a wildcard). */
export function ours(pattern) {
  const test = matcher(pattern);
  return allFiles().filter((path) => test.test(path.slice(path.lastIndexOf(sep) + 1)));
}

/** Cells of every markdown table row, without the divider rows. */
export function tableRows(text) {
  return text
    .split("\n")
    .filter((line) => line.startsWith("|") && !/^[|\s:-]+$/.test(line))
    .map((line) => line.trim().replace(/^\||\|$/g, "").split("|").map((cell) => cell.trim()));
}

/** The names under each [table] of a TOML file: { "dependencies": ["slint", …], … }. */
export function tomlTables(text) {
  const tables = {};
  let current = "";
  for (const line of text.split("\n")) {
    const header = line.match(/^\s*\[([^\]]+)\]\s*$/);
    if (header) {
      current = header[1].trim();
      tables[current] ??= [];
      continue;
    }
    const key = line.match(/^\s*([A-Za-z0-9_.-]+)\s*=/);
    if (key && current) tables[current].push({ key: key[1], line });
  }
  return tables;
}
