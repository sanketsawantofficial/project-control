setsid nohup emulator -avd p -no-window -gpu swiftshader_indirect -no-snapshot -no-boot-anim -no-audio -no-metrics > /tmp/emu.log 2>&1 < /dev/null &
for i in $(seq 60); do [ "$(adb shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ] && break; sleep 2; done; echo boot $SECONDS; sleep 5
adb install -r /tmp/b10/KreZ-Control-android-1.0.0-beta.10.apk
go 5; P first; T "See a sample deck"; sleep 1; P sample; W
