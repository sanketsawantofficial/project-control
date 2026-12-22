// What the pages show about this version and its downloads, from scripts/prepare.mjs.
import data from "../data/build.json";

export interface Download {
  url: string;
  size: number;
  /** The served file's SHA-256, when the site holds the file itself. */
  sha256?: string;
}

/** One version's entry in docs/changelog.md: its groups are New, Improved and Fixed. */
export interface Version {
  version: string;
  date: string;
  note: string;
  groups: { name: string; points: string[] }[];
}

export const build = data as {
  name: string;
  version: string;
  /** A test version (a dash in its number): shown as Beta */
  beta: boolean;
  /** The newest stable version (1.0.0 or later), or null */
  stable: string | null;
  /** Its release on GitHub, when the newest is a beta and a stable one exists */
  stableUrl: string;
  siteUrl: string;
  published: string;
  files: { setup: Download; apk: Download };
  /** The newest versions from docs/changelog.md; whats-new.html has them all */
  changes: Version[];
  /** Known issues (docs/known-issues.md), in plain words */
  known: string[];
  apkQr: string;
  /** The home page's Try it here, as a code to open it on a phone; empty without a site address. */
  tryQr: string;
};

/** "14.2 MB", or "download" when the size isn't known (the buttons link to GitHub). */
export function size(file: Download): string {
  if (!file.size) return "download";
  if (file.size >= 1_000_000) return `${(file.size / 1_000_000).toFixed(1)} MB`;
  return `${Math.max(1, Math.round(file.size / 1000))} KB`;
}

const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/** "3 December 2026". */
export function niceDate(stamp: string): string {
  const [year, month, day] = stamp.slice(0, 10).split("-").map(Number);
  return `${day} ${MONTHS[month - 1]} ${year}`;
}

/** "Version 0.39.0 · 3 December 2026". */
export const buildLine = `Version ${build.version}` + (build.published ? ` · ${niceDate(build.published)}` : "");
