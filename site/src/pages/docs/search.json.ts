// What the docs search looks through (site.js): each page's words, fetched when the search
// box is first used, so no page carries every other page's text.
import type { APIRoute } from "astro";
import { PAGES, docHtml, plain } from "../../lib/docs";

export const GET: APIRoute = () =>
  new Response(JSON.stringify(Object.fromEntries(PAGES.map(([stem]) => [stem, plain(docHtml(stem))]))), {
    headers: { "Content-Type": "application/json" },
  });
