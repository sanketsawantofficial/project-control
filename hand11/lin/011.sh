# limit=280
echo "== Wi-Fi off 12 s"; adb shell svc wifi disable; sleep 4; P off4; sleep 8; P off12; W | head -24; adb shell svc wifi enable; till up 90; sleep 2; P back; ss -Htn state established "sport = :8780"
echo "== Wi-Fi off 2 s"; adb shell svc wifi disable; sleep 2; adb shell svc wifi enable; till up 90
echo "== PC app frozen 45 s (sleep)"; kill -STOP $(pgrep -x deck-app); sleep 20; P asleep20; sleep 25; P asleep45; W | head -14; kill -CONT $(pgrep -x deck-app); till up 60; sleep 1; P awake
echo "== PC app closed and opened"; pkill -TERM -x deck-app; sleep 6; P closed; setsid nohup ~/work/project-control/project-control/rel/pc/target/release/deck-app > /tmp/app.log 2>&1 < /dev/null & sleep 7; till up 60
