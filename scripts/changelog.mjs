// docs/changelog.md, read for the website's What's new, each GitHub release's notes and
// the next version number (docs/versions.md).
//
//     node scripts/changelog.mjs notes 1.0.0-beta.1   the release notes for a version
//     node scripts/changelog.mjs next                 the next version, from Unreleased
import { readFileSync } from "node:fs";
import { ROOT, isMain, product } from "./product.mjs";

export const GROUPS = ["New", "Improved", "Fixed"];
const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/** Every entry, newest first: { version (null for Unreleased), date ("2026-12-14" or ""),
 * shown ("14 December 2026"), groups: { New: [...], Improved: [...], Fixed: [...] }, note }. */
export function entries(text = readFileSync(`${ROOT}docs/changelog.md`, "utf8")) {
  const found = [];
  let entry = null;
  let group = null;
  for (const line of text.split("\n")) {
    const heading = line.match(/^## (.+)$/);
    if (heading) {
      entry = null;
      group = null;
      const title = heading[1].trim();
      if (title === "Unreleased") entry = { version: null, date: "", shown: "", groups: {}, note: "" };
      const dated = title.match(/^(\S+) · (\d{1,2}) ([A-Z][a-z]+) (\d{4})$/);
      if (dated) {
        const month = MONTHS.indexOf(dated[3]);
        if (month < 0) throw new Error(`"${title}": no month called ${dated[3]}`);
        const date = `${dated[4]}-${String(month + 1).padStart(2, "0")}-${dated[2].padStart(2, "0")}`;
        entry = { version: dated[1], date, shown: `${dated[2]} ${dated[3]} ${dated[4]}`, groups: {}, note: "" };
      }
      if (entry) found.push(entry);
      continue;
    }
    if (!entry) continue;
    const sub = line.match(/^### (.+)$/);
    if (sub) {
      group = sub[1].trim();
      if (!GROUPS.includes(group)) throw new Error(`"### ${group}" under ${entry.version ?? "Unreleased"}: use New, Improved or Fixed`);
      entry.groups[group] = [];
      continue;
    }
    const point = line.match(/^- (.+)$/);
    if (point && group) entry.groups[group].push(point[1].trim());
    else if (line.trim() && !group) entry.note = (entry.note + " " + line.trim()).trim();
  }
  return found;
}

/** The released entries only, newest first. */
export function released(text) {
  return entries(text).filter((entry) => entry.version);
}

/** Markdown for one version's GitHub release. */
export function notes(version, text) {
  const entry = entries(text).find((e) => e.version === version);
  if (!entry) throw new Error(`docs/changelog.md has no entry for ${version}`);
  const parts = [];
  if (entry.note) parts.push(entry.note);
  for (const group of GROUPS) {
    const points = entry.groups[group] ?? [];
    if (points.length) parts.push(`### ${group}\n\n${points.map((p) => `- ${p}`).join("\n")}`);
  }
  return parts.join("\n\n") + "\n";
}

/** The next version after `current`, from what Unreleased holds: a test version goes to
 * its next step (1.0.0-beta.1 -> 1.0.0-beta.2); otherwise New raises the middle number
 * and only Improved or Fixed the last. A breaking change (the first number) is the
 * owner's call, never worked out. */
export function next(current = product("VERSION"), text) {
  const waiting = entries(text).find((e) => !e.version);
  const has = (group) => (waiting?.groups[group] ?? []).length > 0;
  if (!waiting || !GROUPS.some(has)) return null;
  const test = current.match(/^(\d+\.\d+\.\d+)-(alpha|beta|rc)\.(\d+)$/);
  if (test) return `${test[1]}-${test[2]}.${Number(test[3]) + 1}`;
  const [major, minor, patch] = current.split(".").map(Number);
  return has("New") ? `${major}.${minor + 1}.0` : `${major}.${minor}.${patch + 1}`;
}

/** What breaks the rules at the top of docs/changelog.md, as sentences; empty when none. */
export function problems(text) {
  const said = [];
  const all = entries(text);
  if (all.filter((e) => !e.version).length > 1) said.push("More than one Unreleased");
  if (all.findIndex((e) => !e.version) > 0) said.push("Unreleased must come first");
  for (const entry of all) {
    const name = entry.version ?? "Unreleased";
    const order = Object.keys(entry.groups);
    if (order.join() !== GROUPS.filter((g) => order.includes(g)).join()) said.push(`${name}: groups go New, Improved, Fixed`);
    for (const [group, points] of Object.entries(entry.groups)) {
      if (!points.length) said.push(`${name}: ${group} has no points`);
      for (const point of points) {
        if (/\(\d+\.\d+[a-z]?(,|\)| to)/.test(point)) said.push(`${name}: a plan number in "${point}"`);
        if (/`|\.(rs|kt|mjs|md|json|slint)\b/.test(point)) said.push(`${name}: code or a file name in "${point}"`);
        // The website and the release show a point as plain words, so its marks would show too.
        if (/\*\*|\]\(/.test(point)) said.push(`${name}: bold or a link in "${point}", shown as typed`);
        if (point.length > 160) said.push(`${name}: "${point.slice(0, 40)}…" is over 160 characters`);
        if (!/[.!?)]$/.test(point)) said.push(`${name}: "${point}" doesn't end its sentence`);
      }
    }
  }
  return said;
}

if (isMain(import.meta.url)) {
  const [what, version] = process.argv.slice(2);
  if (what === "notes" && version) process.stdout.write(notes(version));
  else if (what === "next") console.log(next() ?? "Nothing under Unreleased yet");
  else {
    console.error("say: notes <version>, or next");
    process.exit(1);
  }
}
