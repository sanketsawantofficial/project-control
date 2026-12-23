# limit=1500
R0=~/work/project-control/project-control; cd $R0; pkill -TERM -x deck-app
gradle -p phone :androidApp:assembleRelease --no-daemon 2>&1 | grep -E "^e:|BUILD"; gradle -p phone :shared:jvmTest --no-daemon --tests "*StillKeysTest" --tests "*TourTest" 2>&1 | tail -15; cp $(ls phone/androidApp/build/outputs/apk/release/*.apk | head -1) /tmp/new/phone.apk
mv ~/.config/project-control /tmp/old-$RANDOM
setsid nohup ~/work/project-control/project-control/pc/target/release/deck-app > /tmp/app.log 2>&1 < /dev/null &
sleep 5; xdotool windowmove $(K) 0 0; sleep .5; C 706 756 1 1; C 187 334; C 414 334; C 692 756 1 2; C 692 756 1 1.5; KS phone
adb install -r /tmp/new/phone.apk; adb shell pm clear $PKG; adb shell pm grant $PKG android.permission.CAMERA; go 5
QR 80 205 176; T "Get started"; T "Continue" 1 2; T "Scan the QR code" 1 8; P empty
C 692 756 1 1.5; C 692 756 1 1.5; sleep 1; P keys; T "Just chatting" 1 2; P pressed; KS tried
