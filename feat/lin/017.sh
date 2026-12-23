# limit=60
adb shell dumpsys power | grep -m1 mWakefulness; go 3; P phone; W | head -12
