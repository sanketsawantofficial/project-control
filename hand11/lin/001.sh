# limit=900
ls -l /tmp/new; ls -l ~/work/project-control/project-control/rel/pc/target/release/deck-app; obs --version
echo no | avdmanager create avd -n p -k "system-images;android-34;google_apis;x86_64" -d pixel_5 --force 2>&1 | tail -1
c=$(ls ~/.android/avd/p.avd/config.ini ~/.config/.android/avd/p.avd/config.ini 2>/dev/null | head -1); echo $c; printf 'hw.keyboard=yes\nhw.ramSize=3072\nhw.cpu.ncore=3\n' >> $c
setsid nohup emulator -avd p -no-window -gpu swangle_indirect -no-snapshot -no-boot-anim -no-audio -no-metrics -camera-back virtualscene -grpc 8554 > /tmp/emu.log 2>&1 < /dev/null &
for i in $(seq 90); do [ "$(adb shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ] && break; sleep 3; done; echo boot $SECONDS; sleep 5
adb install -r /tmp/new/phone.apk; adb shell pm list packages | grep -i "marvin\|accessib\|launcher\|gms"; go 5; P first; W
