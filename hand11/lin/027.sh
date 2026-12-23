# limit=290
hold() { adb shell input motionevent DOWN $1 $2; sleep ${3:-1.2}; adb shell input motionevent UP $1 $2; sleep 1; }
adb shell input keyevent HOME; sleep 1.5; hold 916 1890; P icon; W | head -14; T "Widgets" 1 3; P ours; W | head -30
adb shell input keyevent HOME; sleep 1; echo "== toast after a tile"; adb shell cmd statusbar collapse; adb shell cmd statusbar click-tile $PKG/dev.projectcontrol.deck.ClipTile; for i in 1 2 3 4; do sleep .3; P t$i; done; adb logcat -d -t 400 | grep -iE "toast|krez|projectcontrol" | tail -12
