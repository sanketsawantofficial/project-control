# limit=1500
Get feature/light-keys; cd $W/pc; cargo test --locked --no-fail-fast -p deck-app --test deck_picture --test hand_test > /tmp/t.txt 2>&1; echo "with the fix"; grep -E "panicked at|^test result|^error" -A4 /tmp/t.txt | head -30
git -C $W fetch -q --depth 1 origin develop; git -C $W checkout -q FETCH_HEAD -- pc/app/ui; git -C $W diff --cached --stat | tail -3; cargo test --locked --no-fail-fast -p deck-app --test deck_picture --test hand_test > /tmp/t2.txt 2>&1; echo "without it"; grep -E "panicked at|^test result|^error" -A4 /tmp/t2.txt | head -30; git -C $W reset -q --hard
