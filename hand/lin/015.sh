T "What's new" 1 6; P site; adb shell dumpsys activity activities | grep -m1 -i topResumed; adb shell input keyevent BACK; sleep 1; go 2; P back; adb logcat -d -b crash | grep -c $PKG
