# limit=290
TP() { python3 -I $R/touch.py "$@" >/dev/null; }
TP tap 500 1500 2; sleep 1; P panicked; sleep 2; P p0; for i in 1 2 3 4 5 6 7 8; do TP swipe 300 1500 800 1500; sleep 1.5; P p$i; done
