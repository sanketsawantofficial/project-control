# limit=1500
Get feature/after-beta11; cd $W/pc; cargo build --locked -q -p deck-app --example shots 2>&1 | grep -E "^error" -A6; mkdir -p /tmp/r3; xvfb-run -a ./target/debug/examples/shots /tmp/r3 1 > /tmp/r3.txt 2>&1; for n in routines-problem streaming-plan; do convert /tmp/r3/$n.png -quality 80 $OUT/$n.jpg; done; ls $OUT/*problem*
