# limit=200
KS a; pkill -TERM -x obs; sleep 5; P obsclosed; KS pcobsclosed
adb shell pm clear $PKG; sleep 3; adb shell pm grant $PKG android.permission.CAMERA; go 5; C 70 360 1 1; C 86 361 1 1; KS phones
