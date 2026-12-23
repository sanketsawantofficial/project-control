# limit=290
O=$HOME/work/project-control/project-control; git -C $O fetch -q origin test/hand-beta10; for f in soak2.sh taps.cjs; do git -C $O show FETCH_HEAD:hand11/lin/$f > /tmp/$f; done; mkdir -p $R; cp /tmp/taps.cjs $R/ 2>/dev/null
setsid nohup bash /tmp/soak2.sh 540,654 200,993 > /tmp/soak2.txt 2>&1 < /dev/null &
sleep 45; cat /tmp/soak2.txt; P soak
