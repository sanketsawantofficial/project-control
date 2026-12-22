// The new website: plain pages built ahead of time, no server to break into.
import { readFileSync } from "node:fs";
import { defineConfig } from "astro/config";
import offline from "./scripts/offline.mjs";

// The name and version live in one place: product.toml
const home = readFileSync(new URL("../product.toml", import.meta.url), "utf8");

function value(name) {
  const found = home.match(new RegExp(`^${name} = "([^"]+)"`, "m"));
  if (!found) throw new Error(`${name} is missing from product.toml`);
  return found[1];
}

export default defineConfig({
  output: "static",
  // Pages as files (guide.html), so every address of the current site still works
  build: { format: "file" },
  integrations: [offline()],
  vite: {
    define: {
      __APP_NAME__: JSON.stringify(value("APP_NAME")),
      __APP_VERSION__: JSON.stringify(value("VERSION")),
      __APP_PUBLISHER__: JSON.stringify(value("PUBLISHER")),
    },
  },
});
