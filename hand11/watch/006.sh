# limit=200
T "See a sample deck first" 1 3; P sample; W | head -60; adb shell input keyevent 4; sleep 1; T "Get started" 1 2; P s2; W | cut -c1-120; T "Continue" 1 2; P s3; W | cut -c1-120; adb shell dumpsys meminfo $PKG | grep -E "TOTAL" | head -2
