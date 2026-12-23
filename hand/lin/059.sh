# limit=600
yes 2>/dev/null | sdkmanager "system-images;android-26;google_apis;x86" 2>&1 | tail -2
echo no | avdmanager create avd -n old -k "system-images;android-26;google_apis;x86" -d "Nexus S" --force 2>&1 | tail -2; avdmanager list avd | grep -E "Name|Path"
adb emu kill; sleep 4
setsid nohup emulator -avd old -no-window -gpu swangle_indirect -no-snapshot -no-boot-anim -no-audio -no-metrics -memory 1536 > /tmp/emuold.log 2>&1 < /dev/null &
for i in $(seq 60); do [ "$(adb shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ] && break; sleep 3; done; echo booted $i; adb shell wm size; adb shell wm density; adb shell getprop ro.build.version.release
find ~ /tmp -name "*.apk" -size +2M 2>/dev/null | head
