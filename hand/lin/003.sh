pkill -TERM -x deck-app; pkill -TERM -x obs; sleep 3
python3 - <<'X'
import json,glob,os
f=glob.glob(os.path.expanduser('~/.config/obs-studio/basic/scenes/*.json'));print(f);p=[x for x in f if x.endswith('Untitled.json')][0];d=json.load(open(p))
def a(n,k):return {"prev_ver":536870912,"name":n,"id":k,"versioned_id":k,"settings":{"device_id":"default"},"mixers":255,"sync":0,"flags":0,"volume":1.0,"balance":0.5,"enabled":True,"muted":False,"push-to-mute":False,"push-to-talk":False,"hotkeys":{},"monitoring_type":0,"private_settings":{}}
d["DesktopAudioDevice1"]=a("Desktop Audio","pulse_output_capture");d["AuxAudioDevice1"]=a("Mic/Aux","pulse_input_capture");json.dump(d,open(p,'w'))
X
LIBGL_ALWAYS_SOFTWARE=1 setsid nohup obs --disable-shutdown-check > /tmp/obs.log 2>&1 < /dev/null &
for i in $(seq 40); do (exec 3<>/dev/tcp/127.0.0.1/4455) 2>/dev/null && break; sleep 1; done; sleep 4; Obs GetSpecialInputs '{}' GetSceneList '{}'
setsid nohup ~/work/project-control/project-control/pc/target/release/deck-app > /tmp/app.log 2>&1 < /dev/null &
sleep 5; xdotool windowmove $(K) 0 0; sleep .5; KS first; C 706 756 1 1; KS uses
