# limit=420
emulator -version | head -1; emulator -help 2>&1 | grep -i -A2 "tap\|wifi\|netspeed\|netdelay"
which dnsmasq || sudo apt-get install -y -qq dnsmasq-base >/dev/null 2>&1; which dnsmasq
sudo ip tuntap add dev tap0 mode tap user $USER; sudo ip addr add 192.168.77.1/24 dev tap0; sudo ip link set tap0 up; ip -br addr
echo 1 | sudo tee /proc/sys/net/ipv4/ip_forward; sudo iptables -t nat -A POSTROUTING -s 192.168.77.0/24 ! -o tap0 -j MASQUERADE; sudo iptables -I FORWARD -i tap0 -j ACCEPT; sudo iptables -I FORWARD -o tap0 -j ACCEPT
sudo setsid nohup dnsmasq -k --interface=tap0 --bind-interfaces --dhcp-range=192.168.77.50,192.168.77.90,5m --log-dhcp > /tmp/dns.log 2>&1 < /dev/null &
adb emu kill; sleep 6
setsid nohup emulator -avd p -no-window -gpu swangle_indirect -no-snapshot -no-boot-anim -no-audio -no-metrics -camera-back virtualscene -grpc 8554 -wifi-tap tap0 > /tmp/emu.log 2>&1 < /dev/null &
for i in $(seq 60); do [ "$(adb shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ] && break; sleep 3; done; echo boot $SECONDS; sleep 8
tail -15 /tmp/emu.log; adb shell ip -br addr; adb shell ip route; tail -5 /tmp/dns.log; adb shell ping -c1 -W2 192.168.77.1; adb shell ping -c1 -W2 8.8.8.8
