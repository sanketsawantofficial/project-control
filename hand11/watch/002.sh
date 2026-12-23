# limit=300
sleep 10; P wait20; W; adb logcat -d | grep -i "krez\|projectcontrol\|AndroidRuntime" | tail -15; adb shell settings put system font_scale 1.3; sleep 2; P big; adb shell settings put system font_scale 1.0
adb shell input keyevent KEYCODE_HOME; sleep 2; P home; adb shell input swipe 227 400 227 80 200; sleep 2; P apps; W | head -40
