# limit=290
TP() { python3 -I $R/touch.py "$@" >/dev/null; }
Take walk-results/web phone-new.apk /tmp/phone-new.apk; adb install -r /tmp/phone-new.apk 2>&1 | tail -1; go 8; P open
TP tap 80 235; sleep 1.5; for i in 1 2 3 4 5 6; do TP swipe 300 1500 800 1500; sleep 1.5; P n$i; done
TP tap 540 654; sleep 1.5; P key; TP tap 500 1500 2; sleep 1.2; P act; sleep 1.5; P act2; TP tap 780 2200; sleep 1.5; P panic; TP tap 500 1500 2; sleep 2; P panicked; TP swipe 300 1500 800 1500; sleep 1.5; P p1; TP swipe 300 1500 800 1500; sleep 1.5; P p2
