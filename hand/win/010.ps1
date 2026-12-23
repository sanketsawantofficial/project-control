Shot now; Get-ChildItem "$env:APPDATA\obs-studio" -Recurse -Depth 2 -Name | Select -First 30; Get-Content "$env:APPDATA\obs-studio\plugin_config\obs-websocket\config.json"
Words | sls "OBS|754,"
