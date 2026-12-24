# limit=1200
Get; cd $W/pc; (time cargo test --locked -p deck-app --test hand_test) > /tmp/t.txt 2>&1; grep -E "^test |panicked at|^error|^real" -A3 /tmp/t.txt | grep -v "\.\.\. ok" | head -40
