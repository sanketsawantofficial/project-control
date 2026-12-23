# limit=120
Get-Process deck-app | Stop-Process -Force; Zz 1
$keys=("A scene with a really very long name here","BRB","Just chatting","Gameplay","Starting soon","Ending" | % { "{`"label`":`"$($_.Substring(0,[math]::Min(39,$_.Length)))`",`"action`":{`"do`":`"scene`",`"name`":`"$_`"}}" }) -join ","
"{`"version`":1,`"welcomed`":true,`"miniDeck`":true,`"panic`":[{`"do`":`"scene`",`"name`":`"BRB`"}],`"pages`":[{`"name`":`"Main`",`"keys`":[$keys]}]}" | Set-Content $DATA\pc\deck.json -Encoding utf8NoBOM
Start-Process "$APPDIR\deck-app.exe"; Zz 6; Front; Shot mini; Tap "Deck" 1 TabItem; Zz 1; Shot mini2; Get-ChildItem $DATA\pc -Name; foreach($w in Wins (App).Id){ "$($w.Current.Name) $($w.Current.BoundingRectangle)" }
