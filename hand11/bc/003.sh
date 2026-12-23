# limit=1500
unset DISPLAY; export JAVA_HOME=$JAVA_HOME_21_X64; cd $W; (time npm run -s phone-shots) 2>&1 | grep -v "^$" | tail -12; git status --short | grep -v "docs/design/pc\|img/pc" > $OUT/phoneshots.txt; tar cf $OUT/phoneshots.tar $(git status --short | awk '$1!="D"{print $2}' | grep -v "docs/design/pc\|img/pc"); ls -la $OUT/phoneshots.tar
