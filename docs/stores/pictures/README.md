# The store pictures

Made from the apps' own screens, never mock-ups ([brand.md](../../brand.md)). `google/` is for Google Play, `microsoft/` for the Microsoft Store, and `site/public/img/share.jpg` is what a posted link shows.

`card.html?card=1-deck` draws one picture in a browser; the names are at its end. It reads the screens from a folder beside it, `raw/` (never committed):

- `raw/phone/phone-*.png`: `gradle -p phone :shared:jvmTest --tests "*PhoneShots*" --rerun -Ddeck.shots=<folder>`, with the picture's density in `PhoneShots.kt` raised from 2 to 3 for the run
- `raw/pc/*.png`: `cd pc && cargo run -p deck-app --example shots -- <folder> 1.5`

The Microsoft pictures are those PC screens as they come: `deck-edit`, `home-check`, `look-daylight`, `routines` and `phones-pair`.

Each has its own size: 1080 × 1920 for the phone cards, 1024 × 500 for `feature`, 1200 × 630 for `share`, 1080 × 1080 for `box`. Make them again when a screen in them changes, before the next upload.
