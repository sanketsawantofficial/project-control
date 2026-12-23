# limit=120
Get-Process deck-app | Stop-Process -Force; Zz 1
$j=gc $DATA\pc\deck.json -Raw | ConvertFrom-Json -AsHashtable
$n=0; $j.profiles[0].pages[0].keys=@(@("A scene with a really very long name here","BRB","Just chatting","Gameplay","Starting soon","Ending") | % { $n++; @{id="key0000$n"; label=$_; action=@{do="scene"; name=$_}} })
$j.panic=@(@{do="scene"; name="BRB"}); $j.miniDeck=$true
$j | ConvertTo-Json -Depth 20 | Set-Content $DATA\pc\deck.json -Encoding utf8NoBOM
Start-Process "$APPDIR\deck-app.exe"; Zz 6; Front; Shot mini; Tap "Deck" 1 TabItem; Zz 1; Shot mini2; Get-ChildItem $DATA\pc -Name; foreach($w in Wins (App).Id){ "$($w.Current.Name) $($w.Current.BoundingRectangle)" }
