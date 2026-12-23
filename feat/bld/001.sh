# limit=1700
Get; cd $W/pc; (time cargo build --locked -p deck-app --example shots --bin deck-app) 2>&1 | grep -v "deck-app@" | tail -5
