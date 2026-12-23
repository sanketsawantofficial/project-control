# limit=1500
Get; cd $W/pc; time cargo build --locked -p deck-app --example shots --bin deck-app 2>&1 | grep -v "^warning: deck-app" | tail -20
