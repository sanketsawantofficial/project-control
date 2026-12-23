$p=(& $adb shell pidof com.imarjja.krezcontrol).Trim(); "pid $p"; & $adb logcat -d --pid=$p | Select -Last 60
