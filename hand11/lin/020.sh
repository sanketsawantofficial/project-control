# limit=290
echo "== Wi-Fi off 12 s"; adb shell svc wifi disable; till down 15; sleep 12; adb shell svc wifi enable; till up 60
echo "== PC frozen 60 s"; kill -STOP $(pgrep -x deck-app); till down 45; sleep 15; P asleep; W | head -8; kill -CONT $(pgrep -x deck-app); till up 60; ss -Htn "sport = :8780"
echo "== an IPv6 address in the saved list, as beta.11 left it"; adb root; sleep 3; adb wait-for-device; adb shell am force-stop $PKG; F=/data/data/$PKG/shared_prefs/pairing.xml; adb shell grep hosts $F; adb shell "sed -i 's#<string name=\"hosts\">#&fe80::1234:7e1e:52ff:fe00:1%wlan0,#' $F"; adb shell grep hosts $F; adb logcat -c; go 1; till up 40; P after; adb logcat -d -b crash | grep -c FATAL; adb shell grep hosts $F
