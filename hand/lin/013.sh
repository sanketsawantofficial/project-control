C 1236 610 1 .5; C 1160 240 1 1.2; Obs GetCurrentProgramScene '{}' | cut -c1-80; KS undone; P after; W | sed -n 1,12p
adb shell input keyevent BACK; sleep 1; P back1; W | sed -n 1,10p
