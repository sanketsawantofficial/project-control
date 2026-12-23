# limit=2400
pkill -x new-deck-app; Get; cd $W/pc; (time cargo build --locked -p deck-app --example shots --bin deck-app) 2>&1 | grep -v "deck-app@" | grep -v "^ *Compiling" | tail -40; cp target/debug/deck-app /tmp/new-deck-app; xz -T4 -1 -k -c /tmp/new-deck-app > $OUT/deck-app.xz
