# limit=300
adb emu kill; sleep 6
setsid nohup emulator -avd p -no-window -gpu swangle_indirect -no-snapshot -no-boot-anim -no-audio -no-metrics -camera-back virtualscene -grpc 8554 -feature -WiFiPacketStream -net-tap tap0 -wifi-tap tap0 > /tmp/emu.log 2>&1 < /dev/null &
for i in $(seq 40); do [ "$(adb shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ] && break; sleep 3; done; echo boot $SECONDS; sleep 12
grep -i "wifi\|tap\|net" /tmp/emu.log; ip -br link show tap0; adb shell ip -br addr | grep -v DOWN; adb shell ip route; tail -5 /tmp/dns.log; adb shell ping -c1 -W2 192.168.77.1 | head -2; adb shell ping -c1 -W2 8.8.8.8 | tail -3; adb shell dumpsys wifi | grep -m3 -i "SSID"
