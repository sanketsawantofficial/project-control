# limit=1500
Get feature/smaller-files; cd $W/pc
(time cargo build --locked -p deck-app --example shots) 2>&1 | grep -E "^(error|warning: unused)|real" -A8 | head -50
for t in 100 135 150; do mkdir -p /tmp/k$t; xvfb-run -a ./target/debug/examples/shots /tmp/k$t 1 $t > /tmp/k$t.txt 2>&1 & done; wait; for t in 100 135 150; do tail -n1 /tmp/k$t.txt; done
for t in 100 135 150; do mkdir -p /tmp/l$t; find /tmp/k$t -name "*.png" | xargs -P4 -I{} sh -c 'convert {} -quality 72 /tmp/l'$t'/$(basename {} .png).jpg'; tar cf $OUT/text$t.tar -C /tmp/l$t .; done; ls -la $OUT/text*.tar
