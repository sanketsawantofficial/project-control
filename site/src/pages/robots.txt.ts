// For search engines: every page may be read, and where the list of pages is.
import { build } from "../lib/build";

export function GET(): Response {
  const map = build.siteUrl ? `\nSitemap: ${build.siteUrl}/sitemap.xml\n` : "";
  return new Response(`User-agent: *\nAllow: /\n${map}`);
}
