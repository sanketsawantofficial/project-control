# limit=290
Take walk-results/web phone-new.apk /tmp/phone-new.apk; adb install -r /tmp/phone-new.apk | tail -1; go 3; up && echo UP || { adb uninstall $PKG; adb install /tmp/phone-new.apk | tail -1; adb shell pm grant $PKG android.permission.POST_NOTIFICATIONS; go 4; T "Get started" 1 2; T "Continue" 1 2; Pair; }
P now; till up 20
echo "== PC frozen: how soon the phone knows, and what it shows"; kill -STOP $(pgrep -x deck-app); till down 45; P a; sleep 4; P b; sleep 4; P c; W | head -12; kill -CONT $(pgrep -x deck-app); till up 60
adb shell settings put system screen_off_timeout 14400000; adb shell svc power stayon true
setsid nohup bash $R/soak.sh > /tmp/soak.txt 2>&1 < /dev/null &
sleep 50; cat /tmp/soak.txt
