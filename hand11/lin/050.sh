# limit=290
W | grep -A1 -i "speech output"; adb pull /sdcard/u.xml /tmp/u.xml >/dev/null; grep -o 'checked="[a-z]*"' /tmp/u.xml | tr '\n' ' '; T "Display speech output" 1 1.5; W >/dev/null; grep -o 'checked="[a-z]*"' /tmp/u.xml | tr '\n' ' '; T "Allow" 1 1
TB=com.google.android.marvin.talkback; go 6; adb shell settings put secure enabled_accessibility_services $TB/$TB.TalkBackService; adb shell settings put secure accessibility_enabled 1; sleep 6; P tb0; adb shell input keyevent BACK; sleep 1; go 4; P tb1
for i in 1 2 3 4 5 6; do adb shell input swipe 200 1500 800 1500 90; sleep 1.6; P r$i; done
adb logcat -d | grep -iE "talkback" | tail -20
