# limit=3000
Get; cd $W/pc; (time cargo test --locked --workspace --no-fail-fast) > /tmp/t.txt 2>&1; grep -E "^test .*FAILED|panicked at|^test result: F|^error|^real" /tmp/t.txt | head -60; grep -c "\.\.\. ok" /tmp/t.txt; xz -k -c /tmp/t.txt > $OUT/tests.txt.xz; cd $W; ls tests/vectors/*.new && cp tests/vectors/*.new $OUT/
