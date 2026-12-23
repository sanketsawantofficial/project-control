# limit=1500
Get; cd $N/pc; (time cargo test --locked -p deck-app --test first_run --test templates) 2>&1 | grep -v "deck-app@" | tail -30
