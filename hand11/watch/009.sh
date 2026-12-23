# limit=240
adb shell pm list packages | grep -i krez; adb install -r /tmp/new/*android*.apk | tail -1; adb logcat -c; adb shell am start -W -n $PKG/dev.projectcontrol.deck.MainActivity; sleep 5; adb logcat -d -v brief | grep -iE "krez|projectcontrol|AndroidRuntime|art  " | cut -c1-200 | head -40; P now; W | cut -c1-100 | head -20
