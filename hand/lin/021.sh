tail -15 /tmp/emu.log; ls -t /tmp/android-*/ 2>/dev/null | head; 
setsid nohup emulator -avd p -no-window -gpu swangle_indirect -no-snapshot -no-boot-anim -no-audio -no-metrics -camera-back virtualscene -grpc 8554 > /tmp/emu.log 2>&1 < /dev/null &
for i in $(seq 40); do [ "$(adb shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ] && break; sleep 2; done; echo boot $SECONDS; sleep 3
QR 946 213 232; go 5; T "Scan the QR code" 1 5; P s1; pgrep -c qemu-system; tail -5 /tmp/emu.log
