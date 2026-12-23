// The Docs section and the legal pages: Markdown in src/docs and src/legal, rendered at
// build time (marked, MIT). One short page per task, about what works today.
import { marked } from "marked";
import { build } from "./build";

/** (file stem, title in the sidebar, group), in reading order. */
export const PAGES: [string, string, string][] = [
  ["index", "Docs home", "Start"],
  ["getting-started", "Getting started", "Start"],
  ["connect-phone", "Connect your phone", "Start"],
  ["the-deck", "Using the deck", "Use it"],
  ["decks", "Decks for every job", "Use it"],
  ["work", "Use it for work", "Use it"],
  ["edit-deck", "Change your deck", "Use it"],
  ["share-decks", "Share your decks", "Use it"],
  ["make-it-yours", "Make it yours", "Use it"],
  ["panic-undo", "Panic and Undo", "Use it"],
  ["mic-guard", "Mic Guard", "Use it"],
  ["stats", "Stats", "Use it"],
  ["routines", "Routines", "Use it"],
  ["sounds", "Sound board", "Use it"],
  ["obs-panel", "The panel inside OBS", "Use it"],
  ["android-app", "The Android app", "Use it"],
  ["settings", "Settings and quitting", "Use it"],
  ["before-live", "Before you go live", "Streaming"],
  ["live-chat", "Live chat on your phone", "Streaming"],
  ["giveaway", "Giveaways from chat", "Streaming"],
  ["after-the-stream", "After the stream", "Streaming"],
  ["vertical", "Vertical streams", "Streaming"],
  ["check-connection", "When something doesn't work", "Help"],
  ["testing", "Test it for 14 days", "Help"],
  ["privacy", "Privacy", "Help"],
  ["coming-soon", "Coming soon", "Help"],
];

/** What each page is for, on the docs home's cards: the first sentence of a page often
 * reads oddly alone ("Privacy: No account."). Pages left out use their first sentence. */
export const SUMMARIES: Record<string, string> = {
  "getting-started": "Install the Windows app, turn on OBS's remote control, and find anything with Ctrl+K.",
  "connect-phone": "Pair with the QR code, without a camera, or in a web browser, and what to try if it can't find the PC.",
  "the-deck": "Levels, the show plan and timers, your own words on keys, and Preview.",
  "decks": "Your first deck, switching decks, and decks that come up by themselves.",
  "work": "Meeting and app keys, decks that switch by themselves, and the Focus ring.",
  "edit-deck": "Add, find and change keys, pages and folders, and keys with several steps.",
  "share-decks": "Save your decks to a file, and add decks from a file.",
  "make-it-yours": "Only the modules you use, the phone's look, the bottom bar, colours and icons.",
  "panic-undo": "Hide the stream in one tap, choose what Panic does, and bring it back with Undo.",
  "before-live": "What the check looks at before you go live, and the countdown.",
  "vertical": "A 9:16 stream next to your normal one, with the Aitum Vertical plugin.",
  "mic-guard": "A warning when you talk while muted, or when your mic goes silent.",
  "after-the-stream": "Marks for good moments, and chapters for YouTube for a horizontal stream, a vertical one or both.",
  stats: "Is the stream healthy, and if not, why: the figures OBS gives, every 2 seconds.",
  "routines": "Steps that run by themselves: at a time, when an app opens, or when you go live.",
  "live-chat": "Read your stream's chat on the phone, and how it stays private.",
  giveaway: "Viewers type a keyword in chat to enter, and the app draws a fair winner.",
  "sounds": "Add your own sounds, set them up, and play them from your phone.",
  "obs-panel": "Panic, Undo and Mic Guard inside OBS, with no plugin.",
  "android-app": "Install the Android app, Quick Settings tiles and the home screen widget.",
  "settings": "Closing the window or quitting, backups, and starting over.",
  "check-connection": "What to try when the phone can't connect or a key does nothing.",
  "testing": "For testers: one small thing a day, what to look for, and how to report it.",
  "privacy": "Our promises, and what goes where.",
  "coming-soon": "What we're building next.",
};

const docs = import.meta.glob<string>("../docs/*.md", { query: "?raw", import: "default", eager: true });
const legal = import.meta.glob<string>("../legal/*.md", { query: "?raw", import: "default", eager: true });

function fill(text: string, extra: Record<string, string> = {}): string {
  let out = text.replaceAll("{{APP_NAME}}", build.name).replaceAll("{{VERSION}}", build.version);
  for (const [key, value] of Object.entries(extra)) out = out.replaceAll(`{{${key}}}`, value);
  return out;
}

/** A docs page as HTML. The Markdown is ours, written in this repository. */
export function docHtml(stem: string): string {
  const text = docs[`../docs/${stem}.md`];
  if (text === undefined) throw new Error(`No docs page ${stem}.md`);
  return headed(marked.parse(fill(text), { async: false }));
}

/** Gives each heading an id made of its words, so a page can link to a part of another. */
function headed(html: string): string {
  return html.replace(/<(h[23])>(.*?)<\/\1>/g, (_, tag, words) => {
    const id = unescape(words.replace(/<[^>]+>/g, "")).toLowerCase().replace(/['’]/g, "").replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
    return `<${tag} id="${id}">${words}</${tag}>`;
  });
}

/** HTML's character codes back into characters (the page escapes them again). */
function unescape(text: string): string {
  return text
    .replace(/&#(\d+);/g, (_, code) => String.fromCharCode(Number(code)))
    .replace(/&#x([0-9a-f]+);/gi, (_, code) => String.fromCharCode(parseInt(code, 16)))
    .replace(/&quot;/g, '"')
    .replace(/&lt;/g, "<")
    .replace(/&gt;/g, ">")
    .replace(/&amp;/g, "&");
}

/** Words only, as written, for the search box: site.js finds them in any case. */
export function plain(markup: string): string {
  return unescape(markup.replace(/<[^>]+>/g, " ")).replace(/\s+/g, " ").trim();
}

/** The page's first sentence: what a docs card says the page is about. */
export function summary(markup: string, limit = 96): string {
  const words = [...markup.matchAll(/<p>([\s\S]*?)<\/p>/g)]
    .map((m) => unescape(m[1].replace(/<[^>]+>/g, "")).replace(/\s+/g, " ").trim())
    .find((w) => w) ?? "";
  const sentence = words.split(/(?<=[.!?:])\s/)[0].replace(/:$/, "");
  return sentence.length <= limit ? sentence : sentence.slice(0, limit - 1).replace(/\s+\S*$/, "") + "…";
}

/** The legal pages. */
export const LEGAL: [string, string][] = [
  ["privacy", "Privacy policy"],
  ["terms", "Terms of use"],
  ["licenses", "Open-source licences"],
];
/** Change with the words, never with each build. */
export const UPDATED = "23 December 2026";
/** A page whose words changed after that date. */
const UPDATED_PAGE: Record<string, string> = { licenses: "5 December 2026", terms: "22 December 2026" };

export function legalHtml(stem: string, contact: string): string {
  const text = legal[`../legal/${stem}.md`];
  if (text === undefined) throw new Error(`No legal page ${stem}.md`);
  return marked.parse(fill(text, { UPDATED: UPDATED_PAGE[stem] ?? UPDATED }), { async: false }).replace("{{CONTACT}}", contact);
}
