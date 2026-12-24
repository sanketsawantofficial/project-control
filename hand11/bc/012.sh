# limit=2400
Get; cd $W; (time xvfb-run -a npm run -s pc-shots) 2>&1 | grep -v "deck-app@\|Compiling" | tail -8; git status --short | head -160 > $OUT/pcshots.txt; tar cf $OUT/pcshots.tar $(git status --short | awk '$1!="D"{print $2}'); ls -la $OUT/pcshots.tar
