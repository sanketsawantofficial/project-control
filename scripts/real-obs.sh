#!/bin/bash
# Starts real OBS on a virtual screen, its WebSocket server on port 4455 with no password,
# and waits for it (plan 8.15). Ubuntu's OBS 30 package and Xvfb must be installed:
#   sudo apt-get install -y obs-studio xvfb
# Then: REAL_OBS_URL=ws://127.0.0.1:4455 cargo test -p deck-obs --test real_obs
set -u
config="$HOME/.config/obs-studio"
mkdir -p "$config"
cat > "$config/global.ini" <<'INI'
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
INI
LIBGL_ALWAYS_SOFTWARE=1 nohup xvfb-run -a -s "-screen 0 1280x720x24" \
  obs --disable-shutdown-check --minimize-to-tray > "${TMPDIR:-/tmp}/obs.log" 2>&1 &
for second in $(seq 1 60); do
  if (exec 3<>/dev/tcp/127.0.0.1/4455) 2>/dev/null; then
    echo "OBS is up after $second s"
    exit 0
  fi
  sleep 1
done
echo "OBS did not start; its log:"
tail -40 "${TMPDIR:-/tmp}/obs.log"
exit 1
