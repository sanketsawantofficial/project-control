// How to report a security problem, once a contact email is set on Netlify.
import { contactEmail } from "../../lib/contact";

export function GET(): Response {
  if (!contactEmail) return new Response("Policy: /privacy.html\n");
  const expires = new Date(Date.now() + 365 * 86_400_000).toISOString().slice(0, 10) + "T00:00:00Z";
  return new Response(`Contact: mailto:${contactEmail}\nExpires: ${expires}\nPreferred-Languages: en\nPolicy: /privacy.html\n`);
}
