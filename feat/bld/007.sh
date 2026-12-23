# limit=1500
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_BUILD_JOBS=2
Get; cd $W; npm run -s pc-shots 2>&1 | tail -25; git status --short | grep "jpg" | head -100
for n in deck-new deck-library routines first-run-decks deck-steps deck-folder deck-edit deck-edit-simple; do cp docs/design/pc/$n.jpg $OUT/$STEP-$n.jpg; done; for n in routines deck-edit deck-folder deck-steps; do cp site/public/img/pc/$n.jpg $OUT/$STEP-site-$n.jpg; done
