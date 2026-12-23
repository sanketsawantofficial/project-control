# limit=1200
Get; cd $N/pc; (time cargo clippy --locked -p deck-app --all-targets -- -D warnings) > /tmp/clip.txt 2>&1; grep -v "Compiling\|Checking\|Download\|deck-app@" /tmp/clip.txt | head -120
