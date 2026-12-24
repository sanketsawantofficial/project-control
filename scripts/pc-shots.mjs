// Pictures of the PC app's window (docs/design/pc/), and the website's copies.
//
// Runs the app's picture tool (pc/app/examples/shots.rs: the real engine against a
// stand-in OBS and a stand-in phone, drawn without a screen) and keeps the states worth
// looking at, as JPEG files. Needs Rust and ImageMagick's `convert`.
//
//     npm run pc-shots
import { mkdirSync, mkdtempSync, readdirSync, rmSync, unlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { convert, makeChanges, run } from "./shots.mjs";
import { ROOT } from "./product.mjs";

const OUT = join(ROOT, "docs", "design", "pc");
// The website's copies (plan 6.35): the PC's deck beside the phone on its side
const SITE = join(ROOT, "site", "public", "img", "pc");
const FOR_SITE = ["deck-sideways", "after", "deck-edit", "deck-folder", "deck-steps", "home-live", "phones-pair", "phones-pair-browser", "routines", "settings"];
// Every picture, in order: file name, then what it shows
export const KEEP = [
  ["home-check", "Home, off air: the check finds two things"],
  ["home-go-live", "Home: Go live with things to check"],
  ["close-ask", "Closing the window: Keep running or Quit"],
  ["routines", "Routines: When this happens, do these steps"],
  ["routines-problem", "A routine that stopped says why, on two lines"],
  ["home-live", "Home, live: the figures come from OBS"],
  ["home-end-live", "Home, live: End stream asks first"],
  ["home-wide", "Home on a wide screen: figures, the deck with Panic, and chat side by side"],
  ["home-arrange", "Arrange Home: each widget with Drag, Earlier, Later, S, M, L and Remove; the gallery"],
  ["home-evening", "Home in Evening mode: Now playing, lights, quick keys, tomorrow and this week"],
  ["stats-live", "Stats, live: OBS's figures, the bitrate chart and one tip"],
  ["stats-editing", "Stats › Editing: the PC's graphics card, memory and space, and what the editor doesn't share"],
  ["stats-meetings", "Stats › Meetings: Windows' mic and the PC's load during a call"],
  ["home-no-obs", "Home: OBS is closed"],
  ["home-small", "Home in a small window"],
  ["palette", "Ctrl+K: the command palette"],
  ["palette-settings", "Ctrl+K finds settings too, by the words people use"],
  ["after", "After the stream: marks as chapters, clips and Mic Guard catches"],
  ["after-both", "After the stream, horizontal and vertical: each stream its own chapters"],
  ["streaming-plan", "Streaming › Show plan: the parts of the show, from Gaming night"],
  ["streaming-chat", "Streaming › Chat: your channels and chat on your screen"],
  ["streaming-giveaway", "Streaming › Giveaway: entries from chat by a keyword, and a fair draw"],
  ["streaming-giveaway-wheel", "Streaming › Giveaway, Last one left: each spin knocks a name out, and the wheel's page for OBS"],
  ["home-both", "Home: the last stream's bar for each, horizontal and vertical"],
  ["home-bar-tip", "Home: a scene's tip on the Last stream bar, and a scene left out of the chapters"],
  ["after-bar", "Chapters: each stream's bar, its names leave a scene out of the chapters"],
  ["deck", "Deck: the keys as the phones show them, while live"],
  ["deck-favourites", "Deck, off air: Put your favourites first?"],
  ["home-update", "Home, off air: a newer version is ready, with What's new and Download"],
  ["home-crash", "Home, off air: something went wrong last time, with a report to copy or Not now"],
  ["deck-small", "Deck in a 960 x 600 window"],
  ["deck-1366", "Deck on a 1366 x 768 laptop"],
  ["deck-upright", "Deck: the phone upright, its keys scroll"],
  ["deck-module-off", "Deck: Streaming switched off, its keys say Module off"],
  ["deck-sideways", "Deck: the phone on its side, every name whole"],
  ["deck-large", "Deck on a 1920 x 1080 screen"],
  ["deck-folded", "Deck with the sidebar folded to icons"],
  ["deck-panic-panel", "Panic's side panel beside the Deck page"],
  ["help", "Help for the Deck page, from the ? beside its name"],
  ["deck-auto", "Comes up by itself, from the deck tab's menu"],
  ["deck-edit", "Deck: editing a key"],
  ["deck-edit-simple", "Edit deck as it first opens: a few things, and More tools for the rest"],
  ["deck-undo-panic", "After Panic: Undo Panic right above the keys"],
  ["deck-edit-watch", "Edit for › Watch: the watch drawn with its six keys and Panic on the crown"],
  ["deck-edit-mini", "Edit for › Mini deck: its window with five keys and Panic last"],
  ["deck-drag", "Deck: dragging a key to a new place"],
  ["deck-new", "Deck: New deck, with the ready decks for your apps"],
  ["deck-library", "Deck: picking what a key does"],
  ["deck-steps", "Deck: a key with two steps"],
  ["deck-folder", "Deck: inside a folder key"],
  ["deck-find", "Deck: Find a key"],
  ["deck-solid", "Keys in the Solid style"],
  ["deck-outline", "Keys in the Outline style"],
  ["deck-select", "Edit deck: three keys picked, with Move to, Colour and Remove"],
  ["deck-bar-add", "Edit deck: + Add on the phone's bar links a key of this deck"],
  ["look-daylight", "Daylight, the light look: Home"],
  ["look-daylight-deck", "Daylight: the Deck page"],
  ["look-studio", "Studio, warm grey with its own ember accent: Home"],
  ["look-studio-deck", "Studio: the Deck page"],
  ["look-mono", "Mono, black and white with outlined keys: Home"],
  ["look-mono-deck", "Mono: the Deck page"],
  ["home-festive", "Home in December: Christmas lights, a Santa hat and a little snow"],
  ["deck-tabs", "Deck, editing: Sounds moved among the pages with ‹ and ›"],
  ["phones-pair", "Phones: adding a phone with the QR code"],
  ["phones-pair-public", "Phones: Windows calls the Wi-Fi public; the four causes open"],
  ["phones-pair-browser", "Phones: pairing a web browser, with its own code and address"],
  ["phones-question", "Phones: pairing without the camera, by matching numbers"],
  ["phones-two", "Phones: two paired phones"],
  ["settings", "Settings: the jump list, profile, chat and OBS"],
  ["settings-small", "Settings on a small laptop: the jump list as a menu"],
  ["settings-all", "Settings: every section, with the mic's level live"],
  ["settings-modes", "Settings › Modes: the four starting modes, Meetings open to edit"],
  ["deck-picture", "A picture of the deck in use, for posting, with the app's mark"],
  ["settings-tips", "Settings › Tips and reminders: what repeats, a switch each, and Quiet mode"],
  ["settings-more", "Settings with More settings open"],
  ["settings-report", "Settings › Privacy with the test report on (stand-in figures)"],
  ["settings-look", "Settings › Look: the looks as squares"],
  ["settings-own-colour", "Settings › Look: Your own colour, with its strip, code and preview"],
  ["first-tip", "The first time a page opens: one short tip with Got it"],
  ["home-big-text", "Home at the biggest text size, 150%"],
  ["settings-big-text", "Settings at the biggest text size: nothing clips"],
  ["settings-modules-off", "Settings with five modules switched off and larger text: their sections put away"],
  ["sounds", "Sounds: the person's own sound board"],
  ["sounds-pads", "Sounds as pads, each with its ⋯ menu"],
  ["about", "About"],
  ["first-run", "First run: the welcome"],
  ["first-run-uses", "First run: Gaming and Streaming picked; Streaming adds OBS"],
  ["first-run-apps", "First run: the apps found on this PC, each with what it adds"],
  ["first-run-look", "First run: your look, with a preview"],
  ["first-run-decks", "First run: your decks for what you picked, and a key to try"],
];

const tool = convert();
const folder = mkdtempSync(join(tmpdir(), "pc-shots-"));
try {
  run("cargo", ["run", "-q", "-p", "deck-app", "--example", "shots", "--", folder], join(ROOT, "pc"));
  mkdirSync(OUT, { recursive: true });
  const changes = makeChanges();
  for (const [name] of KEEP) changes.look(join(folder, `${name}.png`), join(OUT, `${name}.jpg`), `pc/${name}`);
  for (const old of readdirSync(OUT).filter((name) => name.endsWith(".jpg"))) unlinkSync(join(OUT, old));
  for (const [name] of KEEP) {
    run(tool, [join(folder, `${name}.png`), "-quality", "84", join(OUT, `${name}.jpg`)]);
    console.log(`docs/design/pc/${name}.jpg`);
  }
  for (const name of FOR_SITE) {
    changes.look(join(folder, `${name}.png`), join(SITE, `${name}.jpg`), `site/pc/${name}`);
    run(tool, [join(folder, `${name}.png`), "-quality", "82", join(SITE, `${name}.jpg`)]);
    console.log(`site/public/img/pc/${name}.jpg`);
  }
  changes.report();
} finally {
  rmSync(folder, { recursive: true, force: true });
}
