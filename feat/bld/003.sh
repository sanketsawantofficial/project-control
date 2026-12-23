# limit=1700
Get; cd $W/pc; cargo test --locked --no-fail-fast -p deck-app 2>&1 | grep -v "^warning" | Show 260
