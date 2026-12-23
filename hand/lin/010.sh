# limit=400
which ffmpeg; Obs SetVideoSettings '{"baseWidth":1920,"baseHeight":1080,"outputWidth":1920,"outputHeight":1080,"fpsNumerator":60,"fpsDenominator":1}' SetStreamServiceSettings '{"streamServiceType":"rtmp_custom","streamServiceSettings":{"server":"rtmp://127.0.0.1:1935/live","key":"local"}}'
setsid nohup bash -c 'while :; do ffmpeg -loglevel error -listen 1 -i rtmp://127.0.0.1:1935/live/local -c copy -f null - ; sleep 1; done' >/tmp/rtmp.log 2>&1 < /dev/null &
sleep 2; Obs StartStream '{}'; xdotool windowactivate $(K); C 380 50 1 .1; sleep 6; Obs GetStreamStatus '{}' GetStats '{}'
for i in 1 2 3 4 5 6; do (timeout 60 sh -c 'while :; do :; done' &) ; done; sleep 35; Obs GetStreamStatus '{}' GetStats '{}'; C 70 100 1 1.5; KS home; sleep 5; KS home2; P phone; sleep 20; Obs GetStats '{}'; sleep 6; KS homeafter
