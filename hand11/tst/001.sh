# limit=1700
Get; cd $W/pc; time cargo test --locked --workspace -j3 2>&1 | grep -E "^test .*FAILED|panicked|^test result|^error|Running|failures:|assert" | tail -80
