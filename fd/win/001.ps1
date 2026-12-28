# limit=300
$d="$DATA\pc"; node C:\t\mkdeck.cjs $d
$s=(Get-Item C:\t\old\*.exe).FullName; $p=Start-Process $s -ArgumentList "/VERYSILENT","/SUPPRESSMSGBOXES","/NORESTART","/CURRENTUSER" -PassThru; $p.WaitForExit(200000)|Out-Null; "beta.12 installed: exit $($p.ExitCode)"
$exe=(Get-ChildItem "$env:LOCALAPPDATA\Programs" -Recurse -Filter deck-app.exe|Select -First 1).FullName; if(!(App)){Start-Process $exe}; Zz 12
"beta.12 runs: $((App).Id -gt 0), $((Get-Item $exe).VersionInfo.FileVersion)"; Shot beta12
Tap "Deck" 1 TabItem; Zz 1; Words | Select -First 80
Stop-Process -Id (App).Id -Force; Zz 1; Copy-Item "$d\deck.json" C:\t\deck-beta12.json; Copy-Item "$d\deck.json" "$env:OUT\deck-beta12.json"
"=== the new app over the same data"
Start-Process C:\t\new\deck-app.exe; Zz 10; Shot new; Words | Select -First 100
Copy-Item "$d\deck.json" "$env:OUT\deck-new.json"
"same deck file: $((Get-FileHash C:\t\deck-beta12.json).Hash -eq (Get-FileHash "$d\deck.json").Hash)"
