// What home.js draws with: every action by group for the wall of keys, and the icons they and
// the drawn deck use, from the app's own lists. A file of its own, as the site's security
// header blocks scripts written in a page.
import type { APIRoute } from "astro";
import { groups, icons } from "../lib/actions";

/** Icons home.js names itself: its keys, buttons and the drawn windows. */
const DRAWN = ["mic", "micOff", "camera", "hand", "share", "leave", "note", "snapLeft", "text", "scissors", "lock", "stream", "lightbulb", "play", "hourglass", "clock",
  "moon", "record", "coffee", "list", "eyeOff", "download", "desktop", "pointer", "star", "heart", "bolt", "headphones", "gamepad"];

/** Two the app has no need of. */
const OWN = {
  qr: "M5 4L8 4Q9 4 9 5L9 8Q9 9 8 9L5 9Q4 9 4 8L4 5Q4 4 5 4Z M16 4L19 4Q20 4 20 5L20 8Q20 9 19 9L16 9Q15 9 15 8L15 5Q15 4 16 4Z M5 15L8 15Q9 15 9 16L9 19Q9 20 8 20L5 20Q4 20 4 19L4 16Q4 15 5 15Z M14 14L14 17 M17 14L20 14 M20 17L20 20 M14 20L17 20 M17 17L17 17.2",
  phone: "M9 2L15 2Q18 2 18 5L18 19Q18 22 15 22L9 22Q6 22 6 19L6 5Q6 2 9 2Z M11 18L13 18",
};

export const GET: APIRoute = () => {
  const wanted = [...new Set([...DRAWN, ...groups.flatMap((group) => group.keys.map(([, icon]) => icon))])];
  const missing = wanted.filter((name) => !icons[name]);
  if (missing.length) throw new Error(`The app has no icon named ${missing.join(", ")}`);
  const data = { icons: { ...OWN, ...Object.fromEntries(wanted.map((name) => [name, icons[name]])) }, groups: groups.map((group) => group.keys) };
  return new Response(`window.HOME = ${JSON.stringify(data)};\n`, { headers: { "Content-Type": "text/javascript" } });
};
