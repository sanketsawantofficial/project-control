# limit=300
sdkmanager --list_installed 2>/dev/null | grep system-images
boot o "system-images;android-23;google_apis;x86_64" "" 'hw.ramSize=1024\nhw.cpu.ncore=2\nhw.lcd.width=480\nhw.lcd.height=800\nhw.lcd.density=240\nhw.keyboard=yes\n'
adb devices; adb shell getprop ro.build.version.release; adb shell wm size; adb shell wm density; adb install -r /tmp/new/*android*.apk; adb shell am start -W -n $PKG/dev.projectcontrol.deck.MainActivity 2>&1 | grep -i time; sleep 6; P first; W; tail -3 /tmp/emu-o.log
