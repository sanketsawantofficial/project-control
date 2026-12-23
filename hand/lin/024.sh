# limit=400
setsid nohup ~/work/project-control/project-control/pc/target/release/deck-app > /tmp/app.log 2>&1 < /dev/null &
sleep 7; pgrep -x obs; xdotool windowmove $(K) 0 0; xdotool windowactivate $(K); sleep .5; C 60 563 1 1; C 1170 110 1 1.5; KS add; QR 948 231 230; adb shell pm grant $PKG android.permission.CAMERA; go 5; T "Get started"; T "Continue" 1 2; T "Scan the QR code" 1 8; P s1; T "Got it" 1 .7; T "Skip" 1 1; T 'Allow$' 1 1; T "Not now" 1 1; T "Controls" 1 1.5
T "Pause recording" 1 .7; P norec; W | sed -n 4,6p; T "Recording on" 1 3; T "Pause recording" 1 .8; P cantpause; T "Recording on" 1 2
(nc -z 127.0.0.1 1935 && echo rtmp up); Obs StartStream '{}'; sleep 6; for i in 1 2 3 4 5 6; do (timeout 50 sh -c 'while :; do :; done' &) ; done; sleep 30; C 1236 758 1 .3; C 70 84 1 1.5; KS home; sleep 30; Obs StopStream '{}' GetStats '{}'
