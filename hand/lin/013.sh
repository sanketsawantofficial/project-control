# limit=200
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
LIBGL_ALWAYS_SOFTWARE=1 setsid nohup obs --disable-shutdown-check > /tmp/obs.log 2>&1 < /dev/null &
for i in $(seq 40); do (exec 3<>/dev/tcp/127.0.0.1/4455) 2>/dev/null && break; sleep 1; done; echo obs $i
setsid nohup ~/work/project-control/project-control/pc/target/release/deck-app > /tmp/app.log 2>&1 < /dev/null &
sleep 6; xdotool search --name . 2>/dev/null | while read w; do echo "$w $(xdotool getwindowname $w)"; done | sort -u -k2 | head -20
import -window root $OUT/$STEP-01-root.png; ls ~/.config/obs-studio
