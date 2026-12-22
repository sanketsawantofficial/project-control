// The ready decks for "Start with a deck made for you" (final design), bundled at build time
// from tests/vectors/templates.json, which pc/app/tests/counts.rs keeps true to the app.
import templatesJson from "../../../tests/vectors/templates.json";

export interface Use { id: string; name: string }
export interface ReadyDeck { id: string; name: string; line: string; uses: string[]; keys: string[]; icons: string[] }

export const uses: Use[] = templatesJson.uses;
export const decks: ReadyDeck[] = templatesJson.decks;

// The gallery's ready decks (New deck in the app), by name, straight from the app's own files
const files = import.meta.glob<{ default: { profiles: { name: string }[] } }>("../../../pc/app/gallery/*.json", { eager: true });
export const gallery: string[] = Object.values(files).map((file) => file.default.profiles[0]?.name ?? "").sort();
