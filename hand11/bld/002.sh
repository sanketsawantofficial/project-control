# limit=900
cd $W/pc; mkdir -p /tmp/pcs; (time timeout 600 xvfb-run -a target/debug/examples/shots /tmp/pcs) 2>&1 | grep -v "^[a-z0-9-]*\.png$" | tail -12; ls /tmp/pcs | wc -l; mkdir -p $OUT/pcs; for f in /tmp/pcs/*.png; do convert $f -quality 88 $OUT/pcs/$(basename $f .png).jpg; done; cp /tmp/pcs/home-festive.png $OUT/; du -sh $OUT/pcs
