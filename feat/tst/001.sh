# limit=1700
Get; cd $W/pc; (time cargo test --locked -p deck-core --no-run) 2>&1 | tail -5
