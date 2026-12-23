# limit=240
st() { adb shell am start -n $PKG/dev.projectcontrol.deck.MainActivity >/dev/null; sleep ${1:-3}; }
T "GOT IT"; st 4; P again; W | cut -c1-100; adb shell input swipe 240 420 240 120 300; sleep 1; P scrolled; T "See a sample deck first" 1 3; P sample; W | cut -c1-100; adb shell input keyevent 4; sleep 1; T "Get started" 1 2; P s2; W | cut -c1-100; T "Continue" 1 2; P s3; W | cut -c1-120; adb shell dumpsys meminfo $PKG | grep -E "TOTAL" | head -2; adb logcat -d -v brief | grep -A12 "FATAL EXCEPTION" | grep -v uiautomator | tail -20
