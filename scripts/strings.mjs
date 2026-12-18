// Every word users read, in one table (plan 4.27): the PC window's words from its .slint
// files, the phone's from its English-to-Hindi list, each checked against the voice rules
// in docs/brand.md. Writes docs/strings.md; the new wording is agreed there with the owner
// before any screen changes.
//
//     npm run strings
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ROOT } from "./product.mjs";

/** What the voice table says not to do, as a short reason. */
export function flags(words) {
  const found = [];
  if (/!/.test(words)) found.push("exclamation mark");
  if (/\b(error|failed|successfully|please|invalid)\b/i.test(words)) found.push("system word");
  if (/ {2,}/.test(words.replace(/ {2}·/g, ""))) found.push("double space");
  if (/\b(\w+) \1\b/i.test(words)) found.push("doubled word");
  if (/\bco-?pilot\b|stream deck/i.test(words)) found.push("word we don't use");
  const capitals = words.split(" ").filter((w) => /^[A-Z][a-z]{2,}$/.test(w)).length;
  if (words.split(" ").length >= 3 && capitals === words.split(" ").length) found.push("Title Case");
  return found;
}

/** The words a .slint file shows: text, label, hint, description and title strings. */
export function slintWords(source) {
  const words = [];
  for (const match of source.matchAll(/\b(text|label|hint|description|title|placeholder|caption)\s*:\s*"((?:[^"\\]|\\.)*)"/g)) {
    const text = match[2].replace(/\\"/g, '"');
    if (/[a-z]{2}/i.test(text)) words.push(text);
  }
  return words;
}

/** The phone's English words and their Hindi, from Words.kt. */
export function phoneWords(source) {
  const rows = [];
  for (const match of source.matchAll(/^\s*"((?:[^"\\]|\\.)*)" to "((?:[^"\\]|\\.)*)",?$/gm)) rows.push([match[1], match[2]]);
  return rows;
}

/** Phone words shown through t() or a part that translates, with no Hindi yet. */
export function phoneMissing(sources, known) {
  const missing = new Set();
  for (const [file, source] of sources) {
    for (const match of source.matchAll(/\b(t|Chip|Label|LookSection|Toggle|Switch|Pill|Button|app)\("((?:[^"\\$]|\\.)*[a-z](?:[^"\\$]|\\.)*)"/g)) {
      if (!known.has(match[2])) missing.add(`${file}: ${match[2]}`);
    }
  }
  return [...missing];
}

const cell = (text) => text.replace(/\|/g, "\\|").replace(/\{/g, "&#123;");

/** The whole table, as docs/strings.md holds it. */
export function table() {
  const ui = join(ROOT, "pc", "app", "ui");
  const lines = ["# Every word users read (plan 4.27)", "", "Made by `npm run strings` from the code: do not edit by hand. Words the voice rules in brand.md flag are marked. New wording is agreed with the owner first, then changed in the code, then this table is made again.", ""];
  let pcCount = 0;
  let flagged = 0;
  lines.push("## The PC window", "", "| Screen | Words | Flag |", "| --- | --- | --- |");
  for (const file of readdirSync(ui).filter((name) => name.endsWith(".slint")).sort()) {
    const seen = new Set();
    for (const words of slintWords(readFileSync(join(ui, file), "utf8"))) {
      if (seen.has(words)) continue;
      seen.add(words);
      const why = flags(words);
      if (why.length) flagged++;
      pcCount++;
      lines.push(`| ${file.replace(".slint", "")} | ${cell(words)} | ${why.join(", ")} |`);
    }
  }
  // The pages' names and headings, kept in one list for the whole app (plan 6.108)
  const pages = readFileSync(join(ROOT, "pc", "core", "src", "pages.rs"), "utf8");
  const pageWords = [...pages.matchAll(/\bpage\("[^"]+", "([^"]+)"|\bgroup: "([^"]+)"/g)].map((m) => m[1] ?? m[2]);
  for (const words of new Set(pageWords)) {
    const why = flags(words);
    if (why.length) flagged++;
    pcCount++;
    lines.push(`| pages | ${cell(words)} | ${why.join(", ")} |`);
  }
  const phone = phoneWords(readFileSync(join(ROOT, "phone", "shared", "src", "commonMain", "kotlin", "dev", "projectcontrol", "deck", "ui", "Words.kt"), "utf8"));
  lines.push("", "## The phone, in English and Hindi", "", "| English | Hindi | Flag |", "| --- | --- | --- |");
  for (const [english, hindi] of phone) {
    const why = flags(english);
    if (why.length) flagged++;
    lines.push(`| ${cell(english)} | ${cell(hindi)} | ${why.join(", ")} |`);
  }
  lines.splice(4, 0, `${pcCount} on the PC, ${phone.length} on the phone (each with its Hindi), ${flagged} flagged.`, "");
  return { text: lines.join("\n") + "\n", pcCount, phone: phone.length, flagged };
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const made = table();
  writeFileSync(join(ROOT, "docs", "strings.md"), made.text);
  console.log(`docs/strings.md: ${made.pcCount} PC, ${made.phone} phone, ${made.flagged} flagged`);
}
