# limit=1700
cd $W/pc; cargo test --locked --no-fail-fast -p deck-core -p deck-obs -p deck-system 2>&1 | Show 160
