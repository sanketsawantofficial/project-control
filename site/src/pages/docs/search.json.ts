// What the docs search looks through (site.js): each page's words, fetched when the search
// box is first used, so no page carries every other page's text.
import type { APIRoute } from "astro";
import { PAGES, docHtml, plain } from "../../lib/docs";

/** A page's headings and all its words: a word in a heading counts for more. */
function words(html: string) {
  const heads = [...html.matchAll(/<h[1-4][^>]*>(.*?)<\/h[1-4]>/gs)].map((found) => plain(found[1]));
  return { heads: heads.join(" | "), text: plain(html) };
}

export const GET: APIRoute = () =>
  new Response(JSON.stringify(Object.fromEntries(PAGES.map(([stem]) => [stem, words(docHtml(stem))]))), {
    headers: { "Content-Type": "application/json" },
  });
