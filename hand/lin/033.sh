# limit=420
T "Not now" 1 1
Obs SetStreamServiceSettings '{"streamServiceType":"rtmp_custom","streamServiceSettings":{"server":"rtmp://127.0.0.1:1935/live","key":"local"}}'
setsid nohup bash -c 'while :; do ffmpeg -loglevel error -listen 1 -i rtmp://127.0.0.1:1935/live/local -c copy -f null - ; sleep 1; done' >/tmp/rtmp.log 2>&1 < /dev/null &
sleep 2; T "Go live" 1 1.2; T "Test my mic" 1 2; P mictest; sleep 5; P mictest2; adb shell input swipe 540 1700 540 500 200; sleep .7; T "Go live anyway" 1 1; P count; sleep 1; P count2; sleep 4; P live; Obs GetStreamStatus; KS pclive; W | sed -n 4,60p
T "Go live" 1 1; P golivewhenlive; T "Not now" 1 .5
T "Save a clip" 1 .4; P clip; T "Mark this moment" 1 .3; P mark
