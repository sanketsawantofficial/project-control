# limit=420
adb shell wm user-rotation lock 1; sleep 3; P side; W | head -40; T Controls 1 1; P sidectl; T Panic 1 1.5; P sidepanic; W | tail -8; T "Undo all" 1 1; P sideask; T Yes 1 1.5; T Settings 1 1.2; P sideset; adb shell input keyevent 4; sleep .5; T "Find a key" 1 1; P sidefind; adb shell input keyevent 4;adb shell input keyevent 4; adb shell wm user-rotation lock 0; sleep 2; P up
