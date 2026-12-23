# limit=290
df -h / | tail -1; nproc; free -m | sed -n 2p; pgrep -x deck-app; adb shell svc power stayon true; adb shell settings put system screen_off_timeout 86400000; tc qdisc show dev tap0
setsid nohup bash -c 'while :; do ffmpeg -loglevel error -listen 1 -i rtmp://127.0.0.1:1935/live/x -c copy -f null - ; sleep 1; done' > /tmp/rtmp.log 2>&1 < /dev/null &
sleep 1
Obs SetVideoSettings '{"baseWidth":1280,"baseHeight":720,"outputWidth":1280,"outputHeight":720,"fpsNumerator":30,"fpsDenominator":1}' SetStreamServiceSettings '{"streamServiceType":"rtmp_custom","streamServiceSettings":{"server":"rtmp://127.0.0.1:1935/live","key":"x"}}' StartStream '{}' sleep 6000 GetStreamStatus '{}' GetStats '{}'
go 2; P live; W | grep -E "BRB|Gameplay"; top -bn1 | head -14 | tail -8
