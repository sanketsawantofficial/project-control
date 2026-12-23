# limit=420
adb shell cmd statusbar collapse; sleep .5; T Scenes 1 1; P levelsonscenes; W | sed -n 6,40p; adb shell input swipe 200 384 900 384 250; sleep .8; P strip; W | sed -n 6,16p
