# limit=240
T "See a sample deck first" 1 3; P sample; W | cut -c1-100; adb shell input keyevent 4; sleep 1.5; P back; T "Get started" 1 2; P s2; W | cut -c1-100; T "Continue" 1 2; P s3; W | cut -c1-120; adb shell dumpsys meminfo $PKG | grep -E "TOTAL" | head -2; adb logcat -d -v brief | grep -A12 "FATAL EXCEPTION" | tail -20
