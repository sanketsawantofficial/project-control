# limit=280
"=== beta.12, Meet's chat key: old and new"
Stop-Process -Name deck-app -Force; Zz 1; $exe=(Get-ChildItem "$env:LOCALAPPDATA\Programs" -Recurse -Filter deck-app.exe|Select -First 1).FullName; Start-Process $exe; Zz 9; Tap "Deck"; Zz 1.2
Open-Call "chrome" "Meet - abc-defg-hij - Google Chrome"
Tap "Meet" 1 TabItem; Zz .8; Press-Key "M mute" "chrome"; Press-Key "M chat" "chrome"; "front now: $(FrontName)"; Shot after-old
Close-Call "chrome"; Stop-Process -Name deck-app -Force; Zz 1; Start-Process $exe; Zz 8; Tap "Deck"; Zz 1.2; Open-Call "chrome" "Meet - abc-defg-hij - Google Chrome"
Tap "Calls" 1 TabItem; Zz .8; Press-Key "C mute" "chrome"; Press-Key "C chat" "chrome"; "front now: $(FrontName)"; Close-Call "chrome"
