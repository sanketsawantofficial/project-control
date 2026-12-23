# limit=420
adb shell input swipe 900 384 300 384 250; sleep .6; adb shell input tap 510 384; sleep 1.5; P a; W | sed -n 5,30p; adb shell input tap 510 384; sleep .5
adb shell input tap 110 235; sleep 1; for i in 1 2 3; do adb shell input swipe 900 609 300 609 200; sleep .4; done; T "This phone" 1 1; T "Unpair this phone" 1 1.2; P unpairask; W | tail -8
