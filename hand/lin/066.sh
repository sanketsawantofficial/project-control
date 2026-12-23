# limit=300
adb shell input tap 110 235; sleep 1; for i in 1 2 3; do adb shell input swipe 900 609 300 609 200; sleep .4; done; T "This phone" 1 1; T "Unpair this phone" 1 1; T "Unpair" 2 2; T "Scan the QR" 1 5; P usedcode; W | head -20; sleep 3; P usedcode2
