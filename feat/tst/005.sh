# limit=1700
Get; cd $W/pc
cargo test --locked --no-fail-fast -p deck-core -p deck-obs -p deck-system -p deck-link 2>&1 | grep -v "^warning" > /tmp/core.txt; Show 160 < /tmp/core.txt
cargo clippy --locked -p deck-core -p deck-obs -p deck-system -p deck-link --all-targets -- -D warnings 2>&1 | grep -A 14 "^error" | head -90; echo clippy done
