// The Compare page's facts. Every line about another app comes from that maker's own page,
// read on CHECKED; nothing here is a guess or a review. Read the pages again before each
// release (docs/release-checklist.md), and change CHECKED only after reading them all.
import { APP_NAME } from "./product";

/** The day every source below was read. */
export const CHECKED = "2026-12-23";

export interface App {
  name: string;
  /** Its short name over a column, or on a phone beside each fact. */
  short: string;
  /** When it is the better pick, in one or two sentences. */
  pick: string;
  /** Where its facts come from: the maker's own pages. */
  sources: { name: string; url: string }[];
}

export const apps: App[] = [
  {
    name: APP_NAME,
    short: APP_NAME,
    pick: "You stream, and want a deck that tells you when you talk while muted, and hides everything with one key. Or you have an old Android phone in a drawer.",
    sources: [],
  },
  {
    name: "Elgato Stream Deck Mobile",
    short: "Elgato",
    pick: "You want an app on your iPhone, a large shop of plugins and icons, or the same software as Elgato's own keys.",
    sources: [
      { name: "Free keys and Pro prices", url: "https://help.elgato.com/hc/en-us/articles/19662381509261-Stream-Deck-Mobile-Pro" },
      { name: "What the phone needs", url: "https://help.elgato.com/hc/en-us/articles/17162153663117-Elgato-Stream-Deck-Mobile-System-Requirements" },
      { name: "What the computer needs", url: "https://help.elgato.com/hc/en-us/articles/34512594204049-Elgato-Stream-Deck-Software-System-Requirements" },
      { name: "Plugins and the iPhone app", url: "https://www.elgato.com/us/en/s/stream-deck-mobile" },
    ],
  },
  {
    name: "Touch Portal",
    short: "Touch Portal",
    pick: "You want to pay once, need very big pages, or have a phone even older than Android 6.",
    sources: [{ name: "Prices, limits and what it runs on", url: "https://www.touch-portal.com" }],
  },
  {
    name: "Macro Deck",
    short: "Macro Deck",
    pick: "You use a Mac or Linux, want open source, or want plugins that a person has checked.",
    sources: [
      { name: "Prices and what it includes", url: "https://macro-deck.app/compare" },
      { name: "What it runs on", url: "https://macro-deck.app/download" },
      { name: "The Android app", url: "https://play.google.com/store/apps/details?id=app.macrodeck.companion&hl=en_US" },
    ],
  },
];

/** One fact for each app, in the order of `apps`. */
export const facts: { topic: string; answers: string[] }[] = [
  {
    topic: "Price",
    answers: [
      "Free during the beta. The safety net stays free after it",
      "6 keys free. More keys: $2.99 a month, $24.99 a year or $49.99 once",
      "2 pages of 8 buttons free. More: $13.99 once, and $6.99 to add more devices",
      "Free on the computer and in a browser. The phone app is $8.99 once, after 7 days free",
    ],
  },
  { topic: "Android phone", answers: ["Android 6 or newer", "Android 9 or newer", "Android 5 or newer", "Android 6 or newer"] },
  {
    topic: "iPhone and iPad",
    answers: ["In the browser only, after a security warning", "An app, for iOS 15 or newer", "An app", "An app, or the browser"],
  },
  {
    topic: "Computer",
    answers: ["Windows 10 or 11", "Windows 11, or macOS 13 or newer", "Windows 10 or 11, macOS 10.13.6 or newer, and Linux as a test version", "Windows, Macs with Apple's own chip, and Linux"],
  },
  { topic: "Plugins from other people", answers: ["None", "Yes, from Elgato's Marketplace", "Yes, with the $13.99 upgrade", "Yes, each one checked by a person"] },
];

/** What only our own docs can back up: each point links to the page that explains it. */
export const safety = [
  { name: "Panic", line: "One key mutes your mic, hides your camera and cuts to your break scene. Undo puts back what was on.", href: "docs/panic-undo.html" },
  { name: "Mic Guard", line: "Start talking while your mic is muted, and your phone turns red and buzzes.", href: "docs/mic-guard.html" },
  { name: "The check before you go live", line: "It looks at your mic, the scene on air and your recording space first, and says what to fix.", href: "docs/before-live.html" },
];

/** What it can't do today, said before anyone installs it. */
export const missing = [
  "It's still a test version, so expect a rough edge.",
  "There is no iPhone, Mac or Linux app.",
  "There are no plugins from other people.",
  "It isn't in Google Play or the Microsoft Store yet, and Windows warns you when you install it.",
];
