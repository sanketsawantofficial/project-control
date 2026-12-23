# limit=300
T "Settings" 1 1.5; P set; T "Large" 1 1; P setl; adb shell input keyevent BACK; sleep 1; P large; T "Settings" 1 1; T "Medium" 1 1; T "Daylight" 1 1; P daylight; adb shell input keyevent BACK; sleep 1; P medium
adb shell settings put system font_scale 2.0; sleep 3; P font2; T "Controls" 1 1; P font2c; adb shell settings put system font_scale 1.0; sleep 2
adb shell settings put system accelerometer_rotation 0; adb shell settings put system user_rotation 1; sleep 3; P side; T "Panic: hide" 1 1.2; P sidepanic; T "Undo all" 1 1; P sideundo; W | tail -5; T "Yes, undo all" 1 1; P sidedone; adb shell settings put system user_rotation 0; sleep 2
