# limit=1500
Get; cd $W/pc; (time cargo build --locked -p deck-app --example shots --bin deck-app) 2>&1 | grep -v "deck-app@" | tail -6; cp target/debug/deck-app /tmp/new-deck-app; ls -la /tmp/new-deck-app; xz -T4 -1 -k -c /tmp/new-deck-app > $OUT/deck-app.xz; ls -la $OUT/deck-app.xz
