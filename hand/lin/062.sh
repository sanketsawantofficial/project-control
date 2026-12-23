# limit=300
adb emu kill; sleep 3; setsid nohup emulator -avd p -no-window -gpu swangle_indirect -no-snapshot -no-boot-anim -no-audio -no-metrics -camera-back virtualscene -grpc 8554 > /tmp/emu.log 2>&1 < /dev/null &
for i in $(seq 50); do [ "$(adb shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ] && break; sleep 3; done; echo booted $i; adb shell cmd package query-receivers --brief -a android.appwidget.action.APPWIDGET_UPDATE | grep -i krez; adb shell dumpsys package $PKG | grep -A2 -i "qs_tile\|QS_TILE" | head
