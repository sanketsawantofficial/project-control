# limit=2400
Get feature/after-beta11; cd $W/pc; (time cargo test --locked -p deck-app --no-fail-fast --test walk --test engine --test first_run) > /tmp/t.txt 2>&1; grep -E "FAILED|panicked at|^test result|^error|^real" -A3 /tmp/t.txt | head -40
