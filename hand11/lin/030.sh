# limit=290
drag() { adb shell input motionevent DOWN $1 $2; sleep 1; for i in 1 2 3 4 5 6; do adb shell input motionevent MOVE $(( $1 + ($3-$1)*i/6 )) $(( $2 + ($4-$2)*i/6 )); sleep .15; done; sleep .8; adb shell input motionevent UP $3 $4; sleep 1.5; }
drag 540 1223 290 700; P one; W | head -30
hold() { adb shell input motionevent DOWN $1 $2; sleep ${3:-1.2}; adb shell input motionevent UP $1 $2; sleep 1; }
adb shell input keyevent BACK; sleep 1; hold 800 1250; T "Widgets" 1 3; T "Search" 1 1; adb shell input text KreZ; sleep 2; T "KreZ" 1 2; drag 540 2003 800 700; P two; W | head -30
