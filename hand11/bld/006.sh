# limit=2400
sudo swapon --show; [ -e /swap20 ] || { sudo fallocate -l 16G /swap20 && sudo chmod 600 /swap20 && sudo mkswap /swap20 > /dev/null && sudo swapon /swap20; }
Get; cd $W/pc; (time cargo build --locked -p deck-app --example shots --bin deck-app) 2>&1 | grep -v "deck-app@" | grep -v "^ *Compiling" | tail -40; cp target/debug/deck-app /tmp/new-deck-app; xz -T4 -1 -k -c /tmp/new-deck-app > $OUT/deck-app.xz
rm -f /tmp/pcs/*.png; (time timeout 600 xvfb-run -a target/debug/examples/shots /tmp/pcs) 2>&1 | grep -v "^[a-z0-9-]*\.png$" | tail -12; ls /tmp/pcs | wc -l; for f in /tmp/pcs/*.png; do convert $f -quality 88 $OUT/pcs/$(basename $f .png).jpg; done
(time cargo test --locked -p deck-app --test templates --test stats --test words -j3) 2>&1 | grep -E "^test .*FAILED|panicked|^test result|^error|left:|right:" | tail -40
