// The ready decks for "Start with a deck made for you" (final design), bundled at build time
// from tests/vectors/templates.json, which pc/app/tests/counts.rs keeps true to the app.
import templatesJson from "../../../tests/vectors/templates.json";

export interface Use { id: string; name: string }
export interface ReadyDeck { id: string; name: string; line: string; uses: string[]; keys: string[] }

export const uses: Use[] = templatesJson.uses;
export const decks: ReadyDeck[] = templatesJson.decks;
