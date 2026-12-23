# limit=290
Take walk-results/web phone-new.apk /tmp/phone-new.apk; adb install -r /tmp/phone-new.apk 2>&1 | tail -1
drag() { adb shell input motionevent DOWN $1 $2; sleep 1; for i in 1 2 3 4 5 6; do adb shell input motionevent MOVE $(( $1 + ($3-$1)*i/6 )) $(( $2 + ($4-$2)*i/6 )); sleep .15; done; sleep .8; adb shell input motionevent UP $3 $4; sleep 1.5; }
hold() { adb shell input motionevent DOWN $1 $2; sleep ${3:-1.2}; adb shell input motionevent UP $1 $2; sleep 1; }
ps aux | grep -c "[d]eck-app"; go 6; up && echo linked; P app; adb shell input keyevent HOME; sleep 2; P home1
Open() { hold 800 1250; T "Widgets" 1 2; T "Search" 1 1; adb shell input text KreZ; sleep 2; W | grep -q "Four keys widget" || T "KreZ Control" 1 2; }
Open; P pick1; Y=$(W | grep "Mic widget" | head -1 | cut -d, -f2 | cut -d' ' -f1); echo mic $Y; drag 540 $((Y-340)) 800 700; P mic
adb shell input keyevent HOME; sleep 1; Open; adb shell input swipe 540 1900 540 900 400; sleep 1; P pick2; W | grep widget
