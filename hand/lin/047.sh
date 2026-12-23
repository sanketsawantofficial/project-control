# limit=420
adb shell settings put system font_scale 2.0; sleep 3; P big1; T Controls 1 1; P big2; adb shell input tap 110 235; sleep 1.2; P bigset;  adb shell input swipe 540 1900 540 700 300; sleep .6; P bigset2; adb shell input keyevent 4; sleep .5; T Panic 1 1.5; P bigpanic; T "Undo all" 1 1; T Yes 1 1.2;
adb shell settings put system font_scale 1.0; sleep 2; adb shell cmd locale set-app-locales com.imarjja.krezcontrol --locales hi-IN; sleep 3; go 2; P hindi; W | head -20
adb shell input tap 110 235; sleep 1.2; P hindiset
