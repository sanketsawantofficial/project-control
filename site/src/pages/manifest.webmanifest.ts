// Installable (a PWA): its name and icons, so phones and laptops can add the site as an app.
import { build } from "../lib/build";

export function GET(): Response {
  const manifest = {
    name: build.name,
    short_name: build.name,
    description: "Your phone, as a control deck for streaming and work.",
    start_url: "./",
    scope: "./",
    display: "standalone",
    background_color: "#0A0912",
    theme_color: "#0A0912",
    icons: [
      { src: "icon-192.png", sizes: "192x192", type: "image/png" },
      { src: "icon-512.png", sizes: "512x512", type: "image/png" },
      { src: "icon-maskable-512.png", sizes: "512x512", type: "image/png", purpose: "maskable" },
    ],
  };
  return new Response(JSON.stringify(manifest, null, 1));
}
