# limit=2400
R0=~/work/project-control/project-control; cd $R0; pkill -TERM -x deck-app
gradle -p phone :androidApp:assembleRelease --no-daemon 2>&1 | grep -E "^e:|BUILD"; cp $(ls phone/androidApp/build/outputs/apk/release/*.apk | head -1) /tmp/new/phone.apk
cd pc && cargo build --release --locked -p deck-app 2>&1 | tail -1; adb install -r /tmp/new/phone.apk
