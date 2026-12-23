# limit=290
TP() { python3 -I $R/touch.py "$@" >/dev/null; }
TP tap 200 654; sleep 1.8; P a; for i in 1 2 3 4 5 6 7 8 9 10; do TP swipe 300 1500 800 1500; sleep 1.7; P n$i; done
TP tap 200 993; sleep 1.5; TP tap 500 1500 2; sleep 1.8; P activated; sleep 1; P later
