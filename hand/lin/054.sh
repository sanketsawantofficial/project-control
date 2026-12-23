# limit=420
adb shell input swipe 540 1700 540 700 300; sleep .8; P below; T "Levels" 1 1; adb shell input tap 1039 384; sleep .3; W | sed -n 5,14p; P afterlevels
adb shell input tap 110 235; sleep 1; for i in 1 2 3; do adb shell input swipe 900 609 300 609 200; sleep .4; done; T "This phone" 1 1; T "Report a problem" 1 1.2; P report; W | tail -20
