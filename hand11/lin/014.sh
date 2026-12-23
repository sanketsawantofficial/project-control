# limit=200
# beta.11 as it is: its saved list now starts with an IPv6 address; forget it and look at the DHCP side first
cat /tmp/dns.log | tail -5; pgrep -ax dnsmasq; adb shell svc wifi disable; sleep 2; adb shell svc wifi enable; sleep 6; adb shell ip -br addr show wlan0
adb logcat -c; go 4; P open; adb logcat -d -b crash | grep -c FATAL; adb shell pidof $PKG; W | head -5
