# limit=420
adb logcat -d -b crash | tail -30; adb shell pidof $PKG; adb shell dumpsys window | grep mCurrentFocus; adb shell settings put system user_rotation 0; go 4; P opened;  W | head; adb shell settings put system user_rotation 1; sleep 2.5; P side; W | head -30; T Controls 1 1; P sidectl; T Panic 1 1.5; P sidepanic; T "Undo all" 1 1; T Yes 1 1.5
