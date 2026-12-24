# limit=1500
Get feature/edits-keep; cd $W; git fetch -q --depth 1 origin develop; git checkout -q FETCH_HEAD -- pc/app/src; git status --short | head -5; cd pc; (time cargo test --locked -p deck-app --test hand_test) > /tmp/t.txt 2>&1; grep -E "^test |panicked at|^error|^real" -A5 /tmp/t.txt | grep -v "\.\.\. ok" | head -40; cd ..; git reset -q --hard
