// The owner's private Studio: plans, wireframes, screens and branding, encrypted.
// The same format as the current site's website/vault.py, so website/owner/vault.js opens
// it: AES-256-GCM with a key made from the passphrase by PBKDF2-SHA256 (400,000 rounds),
// in an unlisted folder named from the passphrase. The footer logo is the only way in.
import { createCipheriv, createHash, pbkdf2Sync, randomBytes } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { posix } from "node:path";
import { marked } from "marked";

const ITERATIONS = 400_000;

// (page id, title, group, source): Markdown from docs/, "fragment" pages from website/owner/
const PAGES = [
  ["dashboard", "Dashboard", "Overview", "generated"],
  ["status", "Where we are", "Plan", "status.md"],
  ["feature-map", "Feature map", "Plan", "feature-map.md"],
  ["modules", "Modules", "Plan", "modules.md"],
  ["product", "Product", "Plan", "product.md"],
  ["roadmap", "Roadmap", "Plan", "roadmap.md"],
  ["decisions", "Decisions", "Plan", "decisions.md"],
  ["rebuild", "The rebuild", "Plan", "rebuild.md"],
  ["wireframes", "Wireframes", "Design", "fragment"],
  ["wireframes-text", "Wireframes (text)", "Design", "design/wireframes.md"],
  ["screens", "Screens", "Design", "generated"],
  ["branding", "Branding", "Design", "fragment"],
  ["brand", "Brand rules", "Design", "brand.md"],
  ["rebuild-architecture", "New apps: how they work", "Build", "rebuild-architecture.md"],
  ["architecture", "Architecture", "Build", "architecture.md"],
  ["code-structure", "Code structure", "Build", "code-structure.md"],
  ["handoff", "Handoff", "Build", "HANDOFF.md"],
  ["try-the-app", "Try the app", "Build", "try-the-app.md"],
  ["website", "Website setup", "Build", "website.md"],
  ["business", "Business", "Later", "business.md"],
  ["legal", "Legal checklist", "Later", "legal-checklist.md"],
];
const DOC_IDS = Object.fromEntries(PAGES.filter((p) => p[3].endsWith(".md")).map((p) => [p[3], p[0]]));

// The new PC app's pictures (docs/design/pc/, made by scripts/pc_shots.py), in order
const NEW_PC_SHOTS = [
  ["home-check", "New PC app: Home, off air, the check finds two things"],
  ["home-go-live", "New PC app: Go live with things to check"],
  ["home-live", "New PC app: Home while live, figures from OBS"],
  ["home-no-obs", "New PC app: OBS is closed"],
  ["home-small", "New PC app: a small window"],
  ["deck", "New PC app: the Deck, keys lit by OBS"],
  ["deck-edit", "New PC app: editing a key"],
  ["deck-library", "New PC app: picking what a key does"],
  ["phones-pair", "New PC app: adding a phone with the QR code"],
  ["phones-question", "New PC app: pairing by matching numbers"],
  ["phones-two", "New PC app: two paired phones"],
  ["settings", "New PC app: Settings"],
  ["settings-all", "New PC app: every Settings section, the mic's level live"],
  ["sounds", "New PC app: the sound board"],
  ["about", "New PC app: About"],
  ["first-run", "New PC app: the first run's welcome"],
];

// The current app's pictures, shared with the public site's img/ folder
const SHOTS = [
  ["img/deck.jpg", "Phone: the deck while live"],
  ["img/panic.jpg", "Phone: after Panic"],
  ["img/mic-guard.jpg", "Phone: Mic Guard alert"],
  ["img/app-home.jpg", "Laptop app: Home"],
  ["img/app-phones.jpg", "Laptop app: Phones"],
  ["img/app-deck.jpg", "Laptop app: Deck editor"],
  ["img/app-micguard.jpg", "Laptop app: Mic Guard"],
  ["img/chat.jpg", "Phone: live chat"],
  ["img/list.jpg", "Phone: keys as a list"],
  ["img/app-bar.jpg", "Laptop app: the phone's bottom bar"],
  ["img/app-settings.jpg", "Laptop app: Settings"],
  ["img/dock.jpg", "Inside OBS: the panel"],
];

const escape = (text) =>
  String(text).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#x27;" })[c]);

export function areaSlug(passphrase) {
  return createHash("sha256").update(`owner-area|${passphrase}`).digest("hex").slice(0, 20);
}

function renderMarkdown(docs, source) {
  const text = readFileSync(new URL(source, docs), "utf8");
  let page = marked.parse(text, { async: false, gfm: true });
  const folder = posix.dirname(source);
  // Links between docs become links between pages of the Studio
  page = page.replace(/href="([^":#]+\.md)(?:#[^"]*)?"/g, (_, target) => {
    const name = posix.normalize(posix.join(folder, target)).replace(/^(\.\/)+/, "");
    const id = DOC_IDS[name];
    return id ? `href="#${id}"` : 'href="#" class="dead-link"';
  });
  // Links outside docs/ (code files, folders) aren't pages here: keep their text only
  return page.replace(/href="(\.\.\/[^"]*)"/g, 'href="#" class="dead-link"');
}

const image = (url) => {
  const kind = url.pathname.endsWith(".png") ? "image/png" : "image/jpeg";
  return `data:${kind};base64,${readFileSync(url).toString("base64")}`;
};

const figure = (src, caption, extra = "") =>
  `<figure class="shot${extra}"><img src="${src}" alt="" loading="lazy"><figcaption>${escape(caption)}</figcaption></figure>`;

function screensPage(docs) {
  const now = SHOTS.map(([src, caption]) => figure(`../../${src}`, caption)).join("");
  const design = new URL("design/", docs);
  const old = readdirSync(design)
    .filter((f) => f.endsWith(".png"))
    .sort()
    .map((f) => figure(image(new URL(f, design)), f.replace(/\.png$/, ""), " old"))
    .join("");
  const newPc = NEW_PC_SHOTS.map(([name, caption]) => [new URL(`design/pc/${name}.jpg`, docs), caption])
    .filter(([file]) => existsSync(file))
    .map(([file, caption]) => figure(image(file), caption))
    .join("");
  return (
    "<h1>Screens</h1><p>The app as it is now, taken from the real code by " +
    "<code>website/screenshots.py</code>.</p>" +
    `<div class="shots">${now}</div>` +
    (newPc
      ? "<h2>The new PC app, as built so far</h2><p>The rebuild in Rust, drawn by the app itself " +
        "against a stand-in OBS and phone (<code>scripts/pc_shots.py</code>).</p>" +
        `<div class="shots">${newPc}</div>`
      : "") +
    (old
      ? "<h2>The first design canvas</h2><p>From before the plan review: kept for reference; " +
        '<a href="#wireframes">Wireframes</a> shows where the screens are going.</p>' +
        `<div class="shots">${old}</div>`
      : "")
  );
}

function dashboardPage(docs, buildLine) {
  const table = renderMarkdown(docs, "modules.md").match(/<table>[\s\S]*?<\/table>/);
  const card = (id, title, words) => `<a class="card" href="#${id}"><b>${title}</b><span>${words}</span></a>`;
  return (
    "<h1>Dashboard</h1>" +
    `<p class="lead">${escape(buildLine)}. Everything here is private: it is encrypted on the ` +
    "website and opens only with your passphrase.</p>" +
    '<div class="cards">' +
    card("status", "Where we are", "Progress and what's left") +
    card("feature-map", "Feature map", "What the app will do, for streaming, work and every day") +
    card("wireframes", "Wireframes", "Where each screen is going") +
    card("screens", "Screens", "The app as it is now") +
    card("branding", "Branding", "Logo, colours, type, words") +
    card("decisions", "Decisions", "What we decided and why") +
    card("handoff", "Handoff", "Every request and what was done") +
    "</div><h2>Modules</h2>" +
    (table ? table[0] : "")
  );
}

function collect(docs, owner, buildLine, appName) {
  const pages = PAGES.map(([id, title, group, source]) => {
    let html;
    if (source === "generated") html = id === "dashboard" ? dashboardPage(docs, buildLine) : screensPage(docs);
    else if (source === "fragment") html = readFileSync(new URL(`${id}.html`, owner), "utf8").replaceAll("{{APP_NAME}}", escape(appName));
    else html = renderMarkdown(docs, source);
    return { id, title, group, html };
  });
  const built = new Date().toISOString().slice(0, 16).replace("T", " ") + " UTC";
  return { built, pages };
}

export function encrypt(passphrase, payload) {
  const salt = randomBytes(16);
  const nonce = randomBytes(12);
  const key = pbkdf2Sync(passphrase, salt, ITERATIONS, 32, "sha256");
  const cipher = createCipheriv("aes-256-gcm", key, nonce);
  const data = Buffer.concat([cipher.update(JSON.stringify(payload), "utf8"), cipher.final(), cipher.getAuthTag()]);
  return {
    v: 1,
    kdf: "PBKDF2-SHA256",
    iterations: ITERATIONS,
    salt: salt.toString("base64"),
    nonce: nonce.toString("base64"),
    data: data.toString("base64"),
  };
}

// Writes public/s/<slug>/ and returns the footer logo's address
export function buildStudio({ root, site, passphrase, appName, buildLine }) {
  const docs = new URL("docs/", root);
  const owner = new URL("website/owner/", root);
  const areas = new URL("public/s/", site);
  rmSync(areas, { recursive: true, force: true });
  const slug = areaSlug(passphrase);
  const folder = new URL(`${slug}/`, areas);
  mkdirSync(folder, { recursive: true });
  const sealed = encrypt(passphrase, collect(docs, owner, buildLine, appName));
  writeFileSync(new URL("vault.json", folder), JSON.stringify(sealed));
  const shell = readFileSync(new URL("shell.html", owner), "utf8").replaceAll("{{APP_NAME}}", escape(appName));
  writeFileSync(new URL("index.html", folder), shell);
  for (const name of ["vault.js", "vault.css"]) copyFileSync(new URL(name, owner), new URL(name, folder));
  console.log("Built the owner's Studio (encrypted).");
  return `s/${slug}/`;
}
