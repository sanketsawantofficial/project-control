# limit=900
try { Set-DisplayResolution -Width 1920 -Height 1080 -Force } catch { "$_" }
choco install obs-studio ffmpeg -y --no-progress | Select-Object -Last 2
$o="$env:APPDATA\obs-studio"; New-Item -ItemType Directory "$o\plugin_config\obs-websocket" -Force | Out-Null
"[General]`nFirstRun=true`nEnableAutoUpdates=false`n[Basic]`nProfile=Untitled`nProfileDir=Untitled`nSceneCollection=Untitled`nSceneCollectionFile=Untitled" | Set-Content "$o\global.ini"; Copy-Item "$o\global.ini" "$o\user.ini"
'{"alerts_enabled":false,"auth_required":true,"first_load":false,"server_enabled":true,"server_password":"abcdefgh","server_port":4455}' | Set-Content "$o\plugin_config\obs-websocket\config.json"
Start-Process "C:\Program Files\obs-studio\bin\64bit\obs64.exe" -ArgumentList "--disable-shutdown-check","--minimize-to-tray" -WorkingDirectory "C:\Program Files\obs-studio\bin\64bit"
Zz 15; Shot obs
Obs CreateScene '{"sceneName":"Starting soon"}' CreateScene '{"sceneName":"Gameplay"}' CreateScene '{"sceneName":"Just chatting"}' CreateScene '{"sceneName":"BRB"}' CreateScene '{"sceneName":"A scene with a really very long name that streamers sometimes make"}' SetCurrentProgramScene '{"sceneName":"Gameplay"}' RemoveScene '{"sceneName":"Scene"}' CreateInput '{"sceneName":"Gameplay","inputName":"Game","inputKind":"color_source_v3","inputSettings":{"color":4283782485,"width":1920,"height":1080}}' CreateInput '{"sceneName":"Gameplay","inputName":"Mic","inputKind":"wasapi_input_capture"}' GetInputList '{}'
Start-Process C:\t\new\new-setup.exe -ArgumentList "/VERYSILENT","/NORESTART"; Zz 20; if(!(App)){Start-Process "$APPDIR\deck-app.exe" -WorkingDirectory $APPDIR; Zz 6}
Front; Shot first; Tap "Get started"; Zz 1; WinShot uses; Words | Select -Last 14
