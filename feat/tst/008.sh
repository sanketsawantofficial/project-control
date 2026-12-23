# limit=2400
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_BUILD_JOBS=2
Get; cd $W/pc; cargo test --locked --no-fail-fast -p deck-app --lib --test bar_deck --test battery_saver --test counts --test device_edit --test engine --test every_shortcut --test gallery --test help --test layout --test locked --test looks --test mini_deck --test network --test palette --test pc_timer --test redraw --test rest --test screen_reader --test sounds_mic --test stats_page --test tips --test tray_alerts --test words > /tmp/a.txt 2>&1; grep -v "^warning" /tmp/a.txt | Show 260
for f in $(git ls-files -o --exclude-standard ../tests/vectors | grep new); do echo "FILE $f"; gzip -c $f | base64 -w0; echo; done
