# limit=290
TP() { python3 -I $R/touch.py "$@"; }
TP swipe 300 1500 800 1500; sleep 1.5; P r1; TP swipe 800 1500 300 1500; sleep 1.5; P l1; TP tap 80 235; sleep 1.5; P t; for i in 1 2 3 4 5 6 7 8 9; do TP swipe 300 1500 800 1500 >/dev/null; sleep 1.4; P n$i; done
