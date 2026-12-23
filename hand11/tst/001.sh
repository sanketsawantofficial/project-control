# limit=2400
Get; cd $W/pc; free -g | head -3; time cargo test --locked --workspace --no-fail-fast -j2 2>&1 | grep -E "^test .*FAILED|panicked|^test result|^error|Running|failures:|assert|left:|right:" | tail -90; cp ../tests/vectors/*.new $OUT/ 2>/dev/null; ls $OUT
