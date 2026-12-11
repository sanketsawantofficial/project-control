# Ready decks (plan 9.3)

Each `.json` file here is one ready deck in the New deck gallery, in the format Decks › Save to a file makes, plus two words for the gallery:

- `group`: its heading, one of `Streaming`, `Editing apps`, `Office`, `Gaming`, `Everyday` (`src/gallery.rs`, `GROUPS`).
- `about`: one line on what it's for.

To add a deck, add a file: `build.rs` builds every file here into the app, and `tests/gallery.rs` checks each one reads, has a heading and holds only built-in actions. A gallery deck never starts programs, opens websites or files, or types or presses keys the person picks: those keys are theirs to make.
