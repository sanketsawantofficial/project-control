# limit=290
Take walk-results/web phone-new.apk /tmp/phone-new.apk; adb install -r /tmp/phone-new.apk 2>&1 | tail -1
go 7; up && echo linked; P app; adb shell input keyevent HOME; sleep 3; P home1; W | sed -n 1,14p; till down 60
Obs scene 2>/dev/null | head -3; adb shell input swipe 800 1200 100 1200 200; sleep 1.5; P home2; W | sed -n 1,14p
