adb emu kill >/dev/null; pip3 install -q --break-system-packages grpcio 2>&1 | tail -1; sudo apt-get install -y -qq qrencode >/dev/null 2>&1; sleep 4
setsid nohup emulator -avd p -no-window -gpu swiftshader_indirect -no-snapshot -no-boot-anim -no-audio -no-metrics -camera-back virtualscene -grpc 8554 > /tmp/emu.log 2>&1 < /dev/null &
for i in $(seq 60); do [ "$(adb shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ] && break; sleep 2; done; echo boot $SECONDS
adb shell settings put system font_scale 1.0; adb shell pm grant $PKG android.permission.CAMERA
qrencode -s 12 -m 4 -o /tmp/q.png 'https://krez-control.netlify.app/pair#v=2&h=10.0.2.2,172.20.176.1&p=8780&f=hdQOgjHXH0jXJo-iD4BwSUlmTBlGZnasWh0udr8-eYU&t=5ZRoQFtkQP00PRkmeZl01A&n=runnervm8z2it'
convert -size 1000x1000 xc:white \( /tmp/q.png -scale 640x640 \) -geometry +180+50 -composite /tmp/p.png
adb emu virtualscene-image wall /tmp/p.png; adb emu virtualscene-image table /tmp/p.png
go 5; adb logcat -c; T "Scan the QR code" 1 3; python3 ~/work/project-control/project-control/hand/lin/pose.py -2.15 0.58 1.9 0 -150 0; sleep 4; P scan; sleep 4; P scan2; W | head -8; adb logcat -d --pid=$(adb shell pidof $PKG) | tail -25
