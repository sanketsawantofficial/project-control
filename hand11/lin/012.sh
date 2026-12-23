# limit=290
sudo iptables -I INPUT -p tcp --dport 8780 ! -i tap0 -j DROP
adb shell am force-stop $PKG; go 4; till up 30; sleep 1; P start; W | head -8
echo "== Wi-Fi off 12 s"; adb shell svc wifi disable; till down 15; sleep 12; P off12; W | head -14; adb shell svc wifi enable; till up 60; sleep 1.5; P back
echo "== PC frozen 45 s (sleep)"; kill -STOP $(pgrep -x deck-app); till down 40; sleep 10; kill -CONT $(pgrep -x deck-app); till up 60; ss -Htn "sport = :8780"
echo "== PC app closed and opened"; pkill -TERM -x deck-app; till down 10; sleep 3; setsid nohup ~/work/project-control/project-control/rel/pc/target/release/deck-app > /tmp/app.log 2>&1 < /dev/null & till up 60
echo "== new address"; sudo ip addr add 192.168.77.2/24 dev tap0; sudo ip addr del 192.168.77.1/24 dev tap0; sudo ip addr show tap0 | grep inet; till down 60; till up 90; P newaddr; W | head -8; ss -Htn "sport = :8780"
