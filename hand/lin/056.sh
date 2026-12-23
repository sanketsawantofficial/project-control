# limit=420
adb shell input tap 537 384; sleep 1; P levoff; adb shell input tap 395 384; sleep 1; P planoff;  adb shell input tap 252 384; sleep 1; P prevoff; W | sed -n 5,16p
echo == fresh; adb shell am force-stop $PKG; go 5; P fresh; adb shell input swipe 900 384 300 384 250; sleep .8; adb shell input swipe 900 384 300 384 250; sleep .8; P strip; W | sed -n 5,16p
