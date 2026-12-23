# limit=230
echo no | avdmanager create avd -n p -k "system-images;android-34;google_apis;x86_64" -d pixel_5 --force 2>&1 | tail -1
c=$(ls ~/.android/avd/p.avd/config.ini ~/.config/.android/avd/p.avd/config.ini 2>/dev/null | head -1); echo $c; printf 'hw.keyboard=yes\nhw.ramSize=3072\nhw.cpu.ncore=3\n' >> $c
setsid nohup emulator -avd p -no-window -gpu swiftshader_indirect -no-snapshot -no-boot-anim -no-audio -no-metrics > /tmp/emu.log 2>&1 < /dev/null &
for i in $(seq 60); do [ "$(adb shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ] && break; sleep 3; done; echo boot $SECONDS
adb install -r /tmp/b10/KreZ-Control-android-1.0.0-beta.10.apk
