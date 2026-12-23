# limit=290
hold() { adb shell input motionevent DOWN $1 $2; sleep ${3:-1.2}; adb shell input motionevent UP $1 $2; sleep 1; }
adb shell input keyevent HOME; sleep 1.5; hold 540 900; W | head -8; T "Widgets" 1 3; P widgets; W | head -20; adb shell input swipe 540 1900 540 500 300; sleep 1; W | grep -i krez; T "KreZ" 1 2; P ours; W | tail -25
