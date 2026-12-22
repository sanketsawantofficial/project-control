// The contact email, set on Netlify (CONTACT_EMAIL); never typed into the repository.
const EMAIL = /^[A-Za-z0-9._%+-]{1,64}@[A-Za-z0-9.-]{1,190}\.[A-Za-z]{2,24}$/;
const raw = String(import.meta.env.CONTACT_EMAIL ?? "").trim();

export const contactEmail: string = EMAIL.test(raw) ? raw : "";

const escape = (text: string) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

/** The sentence the legal pages show. */
export const contactLine: string = contactEmail
  ? `Questions, requests or a security problem: <a href="mailto:${escape(contactEmail)}">${escape(contactEmail)}</a>.`
  : "A contact email will be listed here before the public release. Until then, ask on the project's <a href=\"https://github.com/sanketsawantofficial/project-control/issues\">GitHub page</a>. Everyone can read what is written there, so leave out anything private.";
