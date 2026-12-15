// Reads one Android screen (uiautomator's XML dump) the way a person scans it: each
// thing that can be pressed, with its words (its own, or those inside it), and where
// its centre is. Prints "x y | words", one a line. Used by walk-phone.sh.
import { readFileSync } from "node:fs";

const xml = readFileSync(process.argv[2], "utf8");
const tags = [...xml.matchAll(/<node\b([^>]*?)(\/?)>|<\/node>/g)];
const stack = [];
const found = [];
const attr = (text, name) => (text.match(new RegExp(`\\b${name}="([^"]*)"`)) || [])[1] ?? "";
for (const [whole, attrs, selfClosing] of tags) {
  if (whole === "</node>") {
    const done = stack.pop();
    if (done?.clickable) found.push(done);
    continue;
  }
  const words = [attr(attrs, "text"), attr(attrs, "content-desc")].filter(Boolean).join(" ");
  for (const open of stack) if (words) open.words.push(words);
  const bounds = attr(attrs, "bounds").match(/\d+/g)?.map(Number) ?? [0, 0, 0, 0];
  const node = {
    clickable: attr(attrs, "clickable") === "true" && attr(attrs, "package") !== "com.android.systemui",
    words: words ? [words] : [],
    x: Math.round((bounds[0] + bounds[2]) / 2),
    y: Math.round((bounds[1] + bounds[3]) / 2),
  };
  if (selfClosing) {
    if (node.clickable) found.push(node);
  } else stack.push(node);
}
for (const node of found) {
  const words = node.words.join(" ").replace(/&amp;/g, "&").replace(/&#10;/g, " ").slice(0, 60);
  console.log(`${node.x} ${node.y} | ${words || "(no words)"}`);
}
