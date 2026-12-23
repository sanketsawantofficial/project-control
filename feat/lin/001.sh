# limit=700
ls -l /tmp/new $New; obs --version
echo no | avdmanager create avd -n p -k "system-images;android-34;google_apis;x86_64" -d pixel_5 --force 2>&1 | tail -1
c=$(ls ~/.android/avd/p.avd/config.ini ~/.config/.android/avd/p.avd/config.ini 2>/dev/null | head -1); printf 'hw.keyboard=yes\nhw.ramSize=3072\nhw.cpu.ncore=3\n' >> $c
which dnsmasq || sudo apt-get install -y -qq dnsmasq-base >/dev/null 2>&1
sudo ip tuntap add dev tap0 mode tap user $USER; sudo ip addr add 192.168.77.1/24 dev tap0; sudo ip link set tap0 up
echo 1 | sudo tee /proc/sys/net/ipv4/ip_forward >/dev/null; sudo iptables -t nat -A POSTROUTING -s 192.168.77.0/24 ! -o tap0 -j MASQUERADE; sudo iptables -I FORWARD -i tap0 -j ACCEPT; sudo iptables -I FORWARD -o tap0 -j ACCEPT
sudo setsid nohup dnsmasq -k --interface=tap0 --bind-interfaces --dhcp-range=192.168.77.50,192.168.77.90,5m > /tmp/dns.log 2>&1 < /dev/null &
setsid nohup emulator -avd p -no-window -gpu swangle_indirect -no-snapshot -no-boot-anim -no-audio -no-metrics -camera-back virtualscene -grpc 8554 -feature -WiFiPacketStream -wifi-tap tap0 > /tmp/emu.log 2>&1 < /dev/null &
for i in $(seq 90); do [ "$(adb shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ] && break; sleep 3; done; echo boot $SECONDS; sleep 8
adb install -r /tmp/new/*.apk; adb shell ip -br addr | grep -v DOWN; go 5; P first; W | head -20
