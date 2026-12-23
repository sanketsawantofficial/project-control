// The store pictures: raw screens from the walk-results/stores-raw branch, or the website's own until it's there
import { execSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
const raw = "docs/stores/pictures/raw";
mkdirSync(`${raw}/phone`, { recursive: true }); mkdirSync(`${raw}/pc`, { recursive: true });
let real = false;
if (!process.env.STAND_IN) try { execSync("git fetch -q --depth 1 origin walk-results/stores-raw && git archive FETCH_HEAD | tar -x -C " + raw); real = true; } catch { console.log("no raw screens yet"); }
if (!real) {
  for (const n of ["deck", "panic", "guard", "check", "chat", "meetings", "work", "pair"]) copyFileSync(`site/public/img/${n === "guard" ? "mic-guard" : n}.jpg`, `${raw}/phone/phone-${n}.png`);
  copyFileSync("site/public/img/pc/home-live.jpg", `${raw}/pc/home-live.png`);
}
const card = (name, w, h) => ({ name: `card-${name}`, url: `file://${process.cwd()}/docs/stores/pictures/card.html?card=${name}`, w, h });
const jobs = [...["1-deck", "2-panic", "3-mic-guard", "4-check", "5-chat", "6-meetings", "7-work", "8-pair"].map((n) => card(n, 1080, 1920)), card("feature", 1024, 500), card("share", 1200, 630), card("box", 1080, 1080)];
writeFileSync("/tmp/cards.json", JSON.stringify(jobs));
execSync("node handshots/shoot.mjs /tmp/cards.json /tmp/keep", { stdio: "inherit" });
