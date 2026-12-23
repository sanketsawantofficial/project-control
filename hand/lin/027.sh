# limit=120
T "Undo all" 1 1.2; P undone; Obs GetCurrentProgramScene '{}' | cut -c1-80; 
pkill -TERM -x obs; sleep 3; P obsgone; T "BRB" 1 1; P obsgonetap; T "Panic" 1 1.5; P obsgonepanic; W | head -20; KS pcgone
sudo apt-get install -y -qq pulseaudio pulseaudio-utils sox >/dev/null 2>&1; pulseaudio --start --exit-idle-time=-1; pactl load-module module-null-sink sink_name=spk; pactl load-module module-null-sink sink_name=micsink; pactl load-module module-remap-source master=micsink.monitor source_name=vmic; pactl set-default-sink spk; pactl set-default-source vmic
python3 - <<'E'
import json,glob,os
f=glob.glob(os.path.expanduser('~/.config/obs-studio/basic/scenes/*.json'));print(f);p=[x for x in f if x.endswith('Untitled.json')][0];d=json.load(open(p))
def a(n,k):return {"prev_ver":536870912,"name":n,"id":k,"versioned_id":k,"settings":{"device_id":"default"},"mixers":255,"sync":0,"flags":0,"volume":1.0,"balance":0.5,"enabled":True,"muted":False,"push-to-mute":False,"push-to-talk":False,"hotkeys":{},"monitoring_type":0,"private_settings":{}}
d["DesktopAudioDevice1"]=a("Desktop Audio","pulse_output_capture");d["AuxAudioDevice1"]=a("Mic/Aux","pulse_input_capture");json.dump(d,open(p,'w'))
E
LIBGL_ALWAYS_SOFTWARE=1 setsid nohup obs --disable-shutdown-check --minimize-to-tray > /tmp/obs.log 2>&1 < /dev/null &
sleep 7; P back; Obs GetSpecialInputs '{}'; KS pcback
