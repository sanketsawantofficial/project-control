# limit=300
LIBGL_ALWAYS_SOFTWARE=1 setsid nohup obs --disable-shutdown-check > /tmp/obs.log 2>&1 < /dev/null &
for i in $(seq 40); do (exec 3<>/dev/tcp/127.0.0.1/4455) 2>/dev/null && break; sleep 1; done; sleep 6
C 88 70 1 1; C 1192 240 1 .5; C 1236 756 1 1; KS phones; xdotool mousemove 60 640; xdotool click 1; sleep 1; KS phones2; 
go 2; P now; W | head -30
