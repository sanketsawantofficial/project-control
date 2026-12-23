# limit=290
hold() { adb shell input motionevent DOWN $1 $2; sleep ${3:-1.2}; adb shell input motionevent UP $1 $2; sleep 1; }
W | grep Search; T "Search" 1 1; adb shell input text KreZ; sleep 2; W | head -20; P found; T "KreZ" 1 2; P ours; W | tail -30
adb logcat -c; adb shell cmd statusbar click-tile $PKG/dev.projectcontrol.deck.ClipTile; sleep 2; P toast; adb logcat -d | grep -iE "toast|quick|tile" | tail -20; adb shell dumpsys package $PKG | grep -i "POST_NOTIF"
