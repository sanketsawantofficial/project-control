# limit=200
$d="$DATA\pc"; Stop-Process -Name deck-app -Force -EA SilentlyContinue; Zz 1; Get-ChildItem $d | % Name
Get-ChildItem $d -Filter "deck*" | Remove-Item -Force -EA SilentlyContinue
node C:\t\mkdeck.cjs $d
$exe=(Get-ChildItem "$env:LOCALAPPDATA\Programs" -Recurse -Filter deck-app.exe|Select -First 1).FullName
"=== beta.12: $((Get-Item $exe).VersionInfo.FileVersion)"; Start-Process $exe; Zz 10; $null=Tap "Got it"; Tap "Deck"; Zz 1.2; $null=Tap "Got it"; WinShot beta12; Words | ? { $_ -like 'Tab*' -or $_ -like 'Button*' } | Select -First 45
Stop-Process -Name deck-app -Force; Zz 1; Copy-Item "$d\deck.json" C:\t\deck-beta12.json; Copy-Item "$d\deck.json" "$env:OUT\deck-beta12.json"
"=== the new app over the same data"
Start-Process C:\t\new\deck-app.exe; Zz 9; $null=Tap "Got it"; Tap "Deck"; Zz 1.2; $null=Tap "Got it"; WinShot new; Words | ? { $_ -like 'Tab*' -or $_ -like 'Button*' } | Select -First 45
Copy-Item "$d\deck.json" "$env:OUT\deck-new.json"
"same keys in the file: $((node -e 'const f=p=>JSON.stringify(JSON.parse(require("fs").readFileSync(p)).profiles);console.log(f(process.argv[1])===f(process.argv[2]))' C:\t\deck-beta12.json "$d\deck.json"))"
