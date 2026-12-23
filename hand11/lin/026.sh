# limit=290
# Widgets on the home screen: long press on an empty place, Widgets, ours
adb shell input keyevent HOME; sleep 1; adb shell am force-stop $PKG; adb shell input swipe 540 900 540 900 900; sleep 2; P menu; W | head -12; T "Widgets" 1 3; P widgets; W | grep -i "krez\|search" ; T "KreZ" 1 3; P ours; W | head -30
