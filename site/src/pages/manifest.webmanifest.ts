// Installable (a PWA): its name and icons, so phones and PCs can add the website as an app.
// It is named as the website: the PC and Android apps have the same icon and the plain name.
import { build } from "../lib/build";

export function GET(): Response {
  const manifest = {
    id: "./",
    name: `${build.name} website`,
    short_name: `${build.name.split(" ")[0]} website`,
    description: `The ${build.name} website: downloads, the install guide and the docs, which also open offline.`,
    lang: "en",
    start_url: "./",
    scope: "./",
    display: "standalone",
    background_color: "#000000",
    theme_color: "#000000",
    icons: [
      { src: "icon-192.png", sizes: "192x192", type: "image/png" },
      { src: "icon-512.png", sizes: "512x512", type: "image/png" },
      { src: "icon-maskable-512.png", sizes: "512x512", type: "image/png", purpose: "maskable" },
    ],
  };
  return new Response(JSON.stringify(manifest, null, 1));
}
