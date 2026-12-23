# limit=420
T "See a sample" 1 3; P sample; W | head -40; adb shell input swipe 400 192 100 192 250; sleep 1; P strip; adb shell settings put system font_scale 1.3; sleep 2; P bigfont; adb shell settings put system font_scale 1.0; sleep 1
adb logcat -d -b crash | tail -5; adb shell dumpsys gfxinfo $PKG | grep -E "Total frames|Janky|50th|90th|99th"
