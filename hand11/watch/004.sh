# limit=120
P o2; T "See a sample deck first" 1 3; P sample; W; adb shell input keyevent 4; sleep 1; T "Get started" 1 2; P s2; W; adb shell dumpsys meminfo $PKG | grep -E "TOTAL|Graphics|Java Heap" | head -5
