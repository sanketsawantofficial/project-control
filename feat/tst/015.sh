# limit=900
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_BUILD_JOBS=2
Get; cd $W/pc
cargo build --locked -p deck-link --example stand_in_pc 2>&1 | tail -2
cd $W; NODE_TLS_REJECT_UNAUTHORIZED=0 node tests/web-deck.mjs pc/link/src/web_deck.html pc/target/debug/examples/stand_in_pc 2>&1 | tail -30
echo "-- the page as it was, which must fail now"; git show origin/develop:pc/link/src/web_deck.html > /tmp/old.html 2>/dev/null || { git fetch -q --depth 1 origin develop; git show FETCH_HEAD:pc/link/src/web_deck.html > /tmp/old.html; }
NODE_TLS_REJECT_UNAUTHORIZED=0 node tests/web-deck.mjs /tmp/old.html pc/target/debug/examples/stand_in_pc 2>&1 | grep -i "fail\|one press\|toast" | head
