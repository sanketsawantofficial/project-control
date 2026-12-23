# limit=420
T "What did you do" 2 .8; P reportbox; adb shell input text hello; adb shell input keyevent 4; sleep .5; adb shell input swipe 540 1900 540 700 300; sleep .8; P reportend; W | tail -9; adb shell input keyevent 4; sleep .8
adb shell input swipe 540 1850 540 900 300; sleep .8; P scrolled; W | grep -c Gameplay
xy=$(W | awk '/132x132 tap \|/{print $1}' | sed -n 5p); W | sed -n 6,14p
adb shell input tap 420 384; sleep 1.2; P tabA; adb shell input tap 280 384; sleep 1.2; P tabB
