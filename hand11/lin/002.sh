# limit=320
Xvfb :7 -screen 0 1600x950x24 >/dev/null 2>&1 & sleep 1; openbox >/dev/null 2>&1 & 
mkdir -p ~/.config/obs-studio; cat > ~/.config/obs-studio/global.ini <<'I'
[General]
FirstRun=true
EnableAutoUpdates=false
[Basic]
Profile=Untitled
ProfileDir=Untitled
SceneCollection=Untitled
SceneCollectionFile=Untitled
[OBSWebSocket]
FirstLoad=false
ServerEnabled=true
ServerPort=4455
AlertsEnabled=false
AuthRequired=false
ServerPassword=
I
cp ~/.config/obs-studio/global.ini ~/.config/obs-studio/user.ini
mkdir -p ~/.config/obs-studio/plugin_config/obs-websocket; echo '{"alerts_enabled":false,"auth_required":true,"first_load":false,"server_enabled":true,"server_password":"abcdefgh","server_port":4455}' > ~/.config/obs-studio/plugin_config/obs-websocket/config.json
sudo apt-get install -y -qq pulseaudio pulseaudio-utils sox >/dev/null 2>&1; pulseaudio --start --exit-idle-time=-1; pactl load-module module-null-sink sink_name=spk; pactl load-module module-null-sink sink_name=micsink; pactl load-module module-remap-source master=micsink.monitor source_name=vmic; pactl set-default-sink spk; pactl set-default-source vmic
LIBGL_ALWAYS_SOFTWARE=1 setsid nohup obs --disable-shutdown-check > /tmp/obs.log 2>&1 < /dev/null &
for i in $(seq 40); do (exec 3<>/dev/tcp/127.0.0.1/4455) 2>/dev/null && break; sleep 1; done; echo obs $i; sleep 3
Obs CreateScene '{"sceneName":"Starting soon"}' CreateScene '{"sceneName":"Gameplay"}' CreateScene '{"sceneName":"Just chatting"}' CreateScene '{"sceneName":"BRB"}' CreateScene '{"sceneName":"A scene with a really very long name that streamers sometimes make"}' SetCurrentProgramScene '{"sceneName":"Gameplay"}' RemoveScene '{"sceneName":"Scene"}' CreateInput '{"sceneName":"Gameplay","inputName":"Game","inputKind":"color_source_v3","inputSettings":{"color":4283782485}}' CreateInput '{"sceneName":"BRB","inputName":"Break","inputKind":"color_source_v3","inputSettings":{"color":4278190335}}' CreateInput '{"sceneName":"Just chatting","inputName":"Chat","inputKind":"color_source_v3","inputSettings":{"color":4294901760}}' GetSpecialInputs '{}'
pkill -TERM -x obs; sleep 3
python3 - <<'X'
import json,glob,os
f=glob.glob(os.path.expanduser('~/.config/obs-studio/basic/scenes/*.json'));print(f);p=[x for x in f if x.endswith('Untitled.json')][0];d=json.load(open(p))
def a(n,k):return {"prev_ver":536870912,"name":n,"id":k,"versioned_id":k,"settings":{"device_id":"default"},"mixers":255,"sync":0,"flags":0,"volume":1.0,"balance":0.5,"enabled":True,"muted":False,"push-to-mute":False,"push-to-talk":False,"hotkeys":{},"monitoring_type":0,"private_settings":{}}
d["DesktopAudioDevice1"]=a("Desktop Audio","pulse_output_capture");d["AuxAudioDevice1"]=a("Mic/Aux","pulse_input_capture");json.dump(d,open(p,'w'))
X
LIBGL_ALWAYS_SOFTWARE=1 setsid nohup obs --disable-shutdown-check > /tmp/obs.log 2>&1 < /dev/null &
for i in $(seq 40); do (exec 3<>/dev/tcp/127.0.0.1/4455) 2>/dev/null && break; sleep 1; done; sleep 4; Obs GetSpecialInputs '{}' GetSceneList '{}'
setsid nohup ~/work/project-control/project-control/rel/pc/target/release/deck-app > /tmp/app.log 2>&1 < /dev/null &
sleep 5; xdotool windowmove $(K) 0 0; sleep .5; KS first; C 706 756 1 1; KS uses; C 187 334; C 414 334; KS ticked; C 692 756 1 2; KS apps; C 692 756 1 1.5; KS phone
