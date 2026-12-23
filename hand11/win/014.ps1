# limit=600
try { Set-DisplayResolution -Width 1920 -Height 1080 -Force } catch { "$_" }
$d="$env:APPDATA\obs-studio"; New-Item -ItemType Directory -Force "$d\plugin_config\obs-websocket" | Out-Null
"[General]`nFirstRun=true`nEnableAutoUpdates=false`nConfirmOnExit=false`n[Basic]`nProfile=Untitled`nProfileDir=Untitled`nSceneCollection=Untitled`nSceneCollectionFile=Untitled" | Set-Content "$d\global.ini"; copy "$d\global.ini" "$d\user.ini"
'{"alerts_enabled":false,"auth_required":false,"first_load":false,"server_enabled":true,"server_password":"abcdefgh","server_port":4455}' | Set-Content "$d\plugin_config\obs-websocket\config.json"
Start-Process "C:\Program Files\obs-studio\bin\64bit\obs64.exe" -ArgumentList "--disable-shutdown-check","--disable-updater" -WorkingDirectory "C:\Program Files\obs-studio\bin\64bit"; Zz 12
Obs CreateScene '{"sceneName":"Starting soon"}' CreateScene '{"sceneName":"Gameplay"}' CreateScene '{"sceneName":"Just chatting"}' CreateScene '{"sceneName":"BRB"}' SetCurrentProgramScene '{"sceneName":"Gameplay"}' RemoveScene '{"sceneName":"Scene"}' CreateInput '{"sceneName":"Gameplay","inputName":"Mic","inputKind":"wasapi_input_capture"}' GetSceneList '{}'
Start-Process C:\second\pc\target\release\deck-app.exe -WorkingDirectory C:\second\pc\target\release; Zz 8; Get-Process | ? MainWindowTitle | % { "$($_.Name) | $($_.MainWindowTitle)" }
Front; Shot start; Words -all
