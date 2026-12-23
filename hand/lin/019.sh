# limit=2400
R0=~/work/project-control/project-control; cd $R0; pkill -TERM -x deck-app
gradle -p phone :androidApp:assembleRelease --no-daemon 2>&1 | tail -3; cp $(ls phone/androidApp/build/outputs/apk/release/*.apk | head -1) /tmp/new/phone.apk
cd pc && cargo build --release --locked -p deck-app 2>&1 | tail -2; ls -l target/release/deck-app /tmp/new/phone.apk; git -C $R0 log -1 --format=%h
