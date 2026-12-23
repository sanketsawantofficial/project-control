adb shell input keyevent BACK; T "Pair without the camera" 1 1; P look; sleep 7; P nopc; W; T "Skip for now" 1 2; P skipped; W | tail -4
adb shell cmd uimode night yes; sleep 2; P dark; adb shell settings put system font_scale 2.0; sleep 3; P font2; adb shell am force-stop $PKG; go 5; P font2pair; W | tail -8
