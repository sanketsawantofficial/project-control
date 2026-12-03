// The app's Settings › Updates reads this, only when the person turned it on.
import { build } from "../lib/build";

export function GET(): Response {
  return new Response(JSON.stringify({ version: build.version }));
}
