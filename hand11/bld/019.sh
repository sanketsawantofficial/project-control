# limit=1100
pkill -9 -f new-deck-app; Get; cd $W; git log --oneline -1; (time npm run -s pc-shots) 2>&1 | grep -v "deck-app@\|Compiling" | tail -8; git status --short | head -100 > $OUT/pcshots.txt; tar cf $OUT/pcshots.tar $(git status --short | awk '$1!="D"{print $2}'); ls -la $OUT/pcshots.tar
