adb logcat -d | grep -iE "krez|10186|FATAL|Force stop|has died|Killing.*imarjja|Start proc.*imarjja|scheduleCrash" | cut -c1-240 | tail -60
adb logcat -b crash -d | tail -30 | cut -c1-200; adb shell dumpsys activity exit-info $PKG | head -50 | cut -c1-160
