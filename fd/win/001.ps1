# limit=280
"=== beta.12: Meet's chat key"
Add-Content "$env:WINDIR\System32\drivers\etc\hosts" "`n127.0.0.1 meet.google.com"
$d="$DATA\pc"; $setup=(Get-ChildItem C:\t\old -Filter *.exe).FullName
Start-Process $setup -ArgumentList "/VERYSILENT","/SUPPRESSMSGBOXES","/NORESTART","/CURRENTUSER" -Wait; Zz 3
Stop-Process -Name deck-app -Force -EA SilentlyContinue; Zz 1
node C:\t\mkdeck.cjs $d "" old
$exe=(Get-ChildItem "$env:LOCALAPPDATA\Programs" -Recurse -Filter deck-app.exe|Select -First 1).FullName
Start-Process $exe; Zz 12; $null=Tap "Got it"; Tap "Deck"; Zz 1.2; $null=Tap "Got it"
Open-Call "chrome" "Meet - abc-defg-hij - Google Chrome"
Press-Key "C mute" "chrome"; Press-Key "C chat" "chrome"; "front now: $(FrontName)"
"windows of the app: $((Wins (App).Id | % { $_.Current.Name }) -join ' || ')"; Shot beta12-after-chat
Close-Call "chrome"; Stop-Process -Name deck-app -Force; Zz 1
