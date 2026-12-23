# limit=400
# The old phone: Android 7, 1 GB of memory, small screen
yes | sdkmanager "system-images;android-24;google_apis;x86_64" >/dev/null 2>&1; yes | sdkmanager "system-images;android-23;google_apis;x86_64" >/dev/null 2>&1
adb emu kill; sleep 3
boot o "system-images;android-23;google_apis;x86_64" "Nexus One" 'hw.ramSize=1024\nhw.cpu.ncore=2\n'
adb shell getprop ro.build.version.release; adb shell wm size; adb shell wm density; adb install -r /tmp/new/*android*.apk; adb shell am start -W -n $PKG/dev.projectcontrol.deck.MainActivity 2>&1 | grep -i time; sleep 6; P first; W
