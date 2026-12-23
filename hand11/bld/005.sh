# limit=1500
Get; cd $W/pc; (time cargo build --locked -p deck-app --example shots --bin deck-app) 2>&1 | grep -v "deck-app@" | tail -6; cp target/debug/deck-app /tmp/new-deck-app; xz -T4 -1 -k -c /tmp/new-deck-app > $OUT/deck-app.xz
rm -f /tmp/pcs/*.png; (time timeout 600 xvfb-run -a target/debug/examples/shots /tmp/pcs) 2>&1 | grep -v "^[a-z0-9-]*\.png$" | tail -12; ls /tmp/pcs | wc -l; for f in /tmp/pcs/*.png; do convert $f -quality 88 $OUT/pcs/$(basename $f .png).jpg; done; cp /tmp/pcs/home-festive.png $OUT/; du -sh $OUT/pcs
