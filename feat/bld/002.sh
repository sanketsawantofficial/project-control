# limit=1700
Get; cd $W/pc; cargo check --locked -p deck-app --tests --message-format short 2>&1 | grep -E "error|^warning|Finished|could not" | head -60
