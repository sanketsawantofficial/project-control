# limit=2400
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_BUILD_JOBS=2
Get; cd $W/pc; cargo test --locked --no-fail-fast -p deck-app --test arrange_home --test bar_keys --test calendar --test deck_picture --test editor --test evening_and_updates --test first_run --test hand_test --test icons --test lights_card --test look_feel --test mic_light --test modes_page --test one_copy --test panel --test place --test report --test routine_editor --test setup --test stats --test templates --test tips_reminders --test walk > /tmp/b.txt 2>&1; grep -v "^warning" /tmp/b.txt | Show 260
for f in $(git ls-files -o --exclude-standard ../tests/vectors | grep new); do echo "FILE $f"; gzip -c $f | base64 -w0; echo; done
