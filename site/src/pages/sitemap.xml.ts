// The pages a search engine should know. Left out: the ones that only make sense when you
// arrive there (404, offline, pair) and the light version, which repeats the home page.
import { build } from "../lib/build";
import { LEGAL, PAGES } from "../lib/docs";

const pages = [
  "",
  ...["decks", "guide", "compare", "whats-new"].map((page) => `${page}.html`),
  ...PAGES.map(([stem]) => (stem === "index" ? "docs/" : `docs/${stem}.html`)),
  ...LEGAL.map(([stem]) => `${stem}.html`),
];

export function GET(): Response {
  const list = pages.map((page) => `  <url><loc>${build.siteUrl}/${page}</loc></url>`).join("\n");
  return new Response(`<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${list}\n</urlset>\n`, { headers: { "Content-Type": "application/xml" } });
}
