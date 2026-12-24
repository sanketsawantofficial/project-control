# limit=2400
Get; cd $W/pc; (time cargo clippy --workspace --all-targets --locked -- -D warnings) 2>&1 | grep -v "^warning: deck-app\|Checking\|Compiling" | tail -40
