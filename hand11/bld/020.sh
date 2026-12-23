# limit=900
cd $W; (time npm run -s phone-shots) 2>&1 | tail -8; git status --short | grep -v "docs/design/pc\|img/pc" > $OUT/phoneshots.txt; tar cf $OUT/phoneshots.tar $(git status --short | awk '$1!="D"{print $2}' | grep -v "docs/design/pc\|img/pc"); ls -la $OUT/phoneshots.tar
