# limit=1800
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_BUILD_JOBS=2
Get; cd $W/pc; cargo test --locked --no-fail-fast -p deck-app --lib --test counts --test every_shortcut --test editor --test templates --test gallery --test help --test first_run --test setup --test routine_editor > /tmp/a.txt 2>&1; grep -v "^warning" /tmp/a.txt | Show 260
for f in $(git ls-files -o --exclude-standard ../tests/vectors | grep new); do echo "FILE $f"; gzip -c $f | base64 -w0; echo; done
