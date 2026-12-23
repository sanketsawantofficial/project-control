# limit=290
T "Not now" 1 1; adb shell am force-stop $PKG; go 6; P open
n() { adb shell input keycombination ALT_LEFT DPAD_RIGHT; sleep .9; }
for i in $(seq 1 14); do n; P n$i; done
