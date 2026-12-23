# limit=2400
Get; cd $W/pc; rm -f ../tests/vectors/*.new $OUT/*.new; time cargo test --locked --workspace --no-fail-fast -j3 > /tmp/t2.txt 2>&1; grep -E "^test .*FAILED|panicked|^error|failures:|assert|left:|right:|test result: F" /tmp/t2.txt | tail -60; grep "^test result" /tmp/t2.txt | awk '{p+=$4;f+=$6} END{print "passed",p,"failed",f}'; cp ../tests/vectors/*.new $OUT/ 2>/dev/null; ls $OUT
