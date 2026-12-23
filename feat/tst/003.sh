# limit=1700
Get; cd $W/pc; cargo test --locked -p deck-core -p deck-obs -p deck-system 2>&1 | grep -E "^error|^test .*FAILED|panicked|left:|right:|assertion|^test result|could not compile|  -->" | head -90
