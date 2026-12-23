# limit=420
adb shell input tap 1009 384; sleep .5; T Levels 1 1; T Plan 1 1; P closed; W | sed -n 6,20p; T "Find a key" 1 1.2; P find; adb shell input text game; sleep 1; P findgame; W | tail -8; adb shell input keyevent 4; adb shell input keyevent 4; sleep .5
adb shell cmd statusbar expand-settings; sleep 1; P qs; adb shell cmd statusbar collapse; adb shell dumpsys package $PKG | grep -iE "widget|TileService" | head
