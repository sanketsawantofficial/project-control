# limit=290
TP() { python3 -I $R/touch.py "$@" >/dev/null; }
TP tap 640 2280; sleep 1.5; P panic; TP tap 500 1500 2; sleep 2.5; P panicked; for i in 1 2 3 4 5; do TP swipe 300 1500 800 1500; sleep 1.5; P p$i; done
