# limit=1500
Get feature/edits-keep; cd $W/pc; (time cargo test --locked -p deck-app --test editor --test hand_test --test device_edit --test gallery) > /tmp/t.txt 2>&1; grep -E "^test |panicked at|^error|^real" -A5 /tmp/t.txt | grep -v "\.\.\. ok" | head -70
