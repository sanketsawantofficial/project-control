# limit=280
mkdir -p /tmp/newpc; Take walk-results/web phone-new.apk /tmp/phone-new.apk; Take walk-results/bld deck-app.xz /tmp/d.xz; xz -dc /tmp/d.xz > $New.t; chmod +x $New.t; mv $New.t $New
pkill -TERM -x deck-app; sleep 2; Pc
echo "== the new phone app over beta.11's broken state"; adb install -r /tmp/phone-new.apk; adb logcat -c; go 1; till up 40; P open; W | head -6; adb logcat -d -b crash | grep -c FATAL
for i in 1 2 3; do echo "== PC app closed and opened $i"; pkill -TERM -x deck-app; till down 10; sleep 4; Pc; till up 60; done
echo "== Wi-Fi off 12 s"; adb shell svc wifi disable; till down 15; sleep 12; adb shell svc wifi enable; till up 60
echo "== PC frozen 60 s"; kill -STOP $(pgrep -x deck-app); till down 40; sleep 25; P asleep; W | head -8; kill -CONT $(pgrep -x deck-app); till up 60; ss -Htn "sport = :8780"
adb logcat -d -b crash | grep -c FATAL
