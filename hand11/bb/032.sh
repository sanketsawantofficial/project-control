# limit=1700
Get feature/light-keys; cd $W/pc; cargo test --locked -p deck-app --test deck_picture --test hand_test > /tmp/t.txt 2>&1; echo "with the fix"; grep -E "panicked at|^test result|^error" -A4 /tmp/t.txt | head -30
git -C $W fetch -q --depth 1 origin feature/after-beta11; git checkout -q FETCH_HEAD -- app/ui; cargo test --locked --no-fail-fast -p deck-app --test deck_picture --test hand_test > /tmp/t2.txt 2>&1; echo "without it"; grep -E "panicked at|^test result|^error" -A4 /tmp/t2.txt | head -30; git checkout -q HEAD -- app/ui
