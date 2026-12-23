# limit=200
adb logcat -d -b crash | grep -v "^---" | tail -25
sudo ip addr add 192.168.77.1/24 dev tap0; sudo pkill -x dnsmasq; sleep .5; sudo setsid nohup dnsmasq -k --interface=tap0 --bind-dynamic --dhcp-range=192.168.77.50,192.168.77.90,12h --log-dhcp > /tmp/dns.log 2>&1 < /dev/null &
sleep 1; pgrep -x deck-app || { setsid nohup ~/work/project-control/project-control/rel/pc/target/release/deck-app > /tmp/app.log 2>&1 < /dev/null & sleep 4; }
adb shell ip -br addr show wlan0; go 3; till up 40; P now
for i in 1 2 3; do echo "== PC app closed and opened $i"; pkill -TERM -x deck-app; till down 10; sleep 4; setsid nohup ~/work/project-control/project-control/rel/pc/target/release/deck-app > /tmp/app.log 2>&1 < /dev/null & till up 40; adb logcat -d -b crash | grep -c "FATAL"; adb shell pidof $PKG; go 1; done
