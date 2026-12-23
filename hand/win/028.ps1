& $adb shell uptime; & $adb shell wm size; & $adb shell "am force-stop com.google.android.googlequicksearchbox; pm disable-user --user 0 com.google.android.googlequicksearchbox; pm disable-user --user 0 com.android.vending; input keyevent KEYCODE_WAKEUP"; PShot now; PGo; PShot app; PWords
Get-Process | Sort CPU -desc | Select -First 6 Name,CPU
