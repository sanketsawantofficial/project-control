# limit=2400
cd $W/pc; (time cargo build --release --locked -p deck-app) 2>&1 | grep -v "deck-app@" | tail -4; xz -T4 -1 -k -c target/release/deck-app > $OUT/deck-app-release.xz; ls -la $OUT/*.xz
