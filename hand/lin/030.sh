# limit=420
echo == start obs; LIBGL_ALWAYS_SOFTWARE=1 setsid nohup obs --disable-shutdown-check --minimize-to-tray > /tmp/obs.log 2>&1 < /dev/null &
sleep 9; P obsback; W | sed -n 4,12p; xdotool windowactivate $(K); KS pcback
echo == close pc app; pkill -x deck-app; sleep 1.5; P pc1; sleep 4; P pc5; W; T BRB 1 1; P taplost; T Panic 1 2; P paniclost; W | head -30
setsid nohup ~/work/project-control/project-control/pc/target/release/deck-app > /tmp/app.log 2>&1 < /dev/null &
for i in 1 2 3 4 5 6 7 8; do sleep 2; W | grep -q "Off air" && { echo "phone back after about $((i*3)) s"; break; }; done; P pcback
echo == wifi; adb shell svc wifi disable; adb shell svc data disable; sleep 3; P nowifi; W | head -12; adb shell svc wifi enable; adb shell svc data enable; for i in 1 2 3 4 5 6 7 8; do sleep 2; W | grep -q "Off air" && { echo "wifi back ~$((i*3)) s"; break; }; done; P wifiback
