# limit=2400
Get feature/after-beta11; cd $W; (time xvfb-run -a npm run -s pc-shots) 2>&1 | grep -v "deck-app@\|Compiling" | tail -8; git status --short | head -160 > $OUT/pcshots.txt; tar cf $OUT/pcshots.tar $(git status --short | awk '$1!="D"{print $2}'); ls -la $OUT/pcshots.tar
mkdir -p /tmp/q; xvfb-run -a ./pc/target/debug/examples/shots /tmp/q 1 150 > /tmp/q.txt 2>&1; mkdir -p /tmp/q2; for n in home-evening home-both deck; do convert /tmp/q/$n.png -quality 80 $OUT/big-$n.jpg; done
