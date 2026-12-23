# limit=1500
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_BUILD_JOBS=2
Get; cd $W/pc
cargo test --locked --no-fail-fast -p deck-core 2>&1 | grep -v "^warning" > /tmp/core.txt; Show 160 < /tmp/core.txt | grep -v "result: ok"
cargo test --locked --no-fail-fast -p deck-app --test engine --test layout --test hand_test --test routine_editor > /tmp/a.txt 2>&1; grep -v "^warning" /tmp/a.txt | Show 200
cargo clippy --locked --workspace --all-targets -- -D warnings 2>&1 | grep -v "deck-app@" | grep -A 14 "^error" | head -120; echo clippy done
