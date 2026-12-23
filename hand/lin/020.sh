# limit=400
pkill -x deck-app; pkill -TERM -x obs; sleep 3; ls -d ~/.config/*control* ~/.local/share/*control* 2>/dev/null
for d in ~/.config/project-control ~/.local/share/project-control; do [ -d "$d" ] && mv "$d" /tmp/old-$RANDOM; done
LIBGL_ALWAYS_SOFTWARE=1 setsid nohup obs --disable-shutdown-check > /tmp/obs.log 2>&1 < /dev/null &
for i in $(seq 40); do (exec 3<>/dev/tcp/127.0.0.1/4455) 2>/dev/null && break; sleep 1; done; sleep 4
setsid nohup ~/work/project-control/project-control/pc/target/release/deck-app > /tmp/app.log 2>&1 < /dev/null &
sleep 5; xdotool windowmove $(K) 0 0; sleep .5; KS first; C 706 756 1 1; C 187 334; C 414 334; KS ticked; C 692 756 1 2; C 692 756 1 1.5; KS phone
adb install -r /tmp/new/phone.apk; adb shell pm clear $PKG; adb shell pm grant $PKG android.permission.CAMERA; go 5
QR 80 205 176; T "Get started"; T "Continue" 1 2; T "Scan the QR code" 1 8; P s1; KS pc1; W
