# limit=900
sdkmanager --list 2>/dev/null | grep -o "system-images;[a-z0-9.;_-]*wear[a-z0-9.;_-]*x86[_64]*\|system-images;android-2[34567];[a-z_;0-9-]*x86[_64]*" | sort -u | head -40
yes | sdkmanager "system-images;android-34;android-wear;x86_64" 2>&1 | tail -2
avdmanager list device -c | grep -i wear
boot w "system-images;android-34;android-wear;x86_64" wearos_large_round 'hw.ramSize=2048\n'
adb shell getprop ro.build.version.release; adb shell wm size; adb install -r /tmp/new/*watch*.apk; go 5; P first; W
