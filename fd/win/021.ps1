# limit=280
"=== the new app: Add a key, searching"
Front; $null=Tap "Close new deck" 1 Button; Zz .8; Tap "Calls" 1 TabItem; Zz .8; Wheel 600 500 -10; Zz .8; WinShot page; Tap "Add a key" 1 Button; Zz 1.5; WinShot library
foreach($w in "zoom","teams","google meet","mute zoom","teams chat"){ Keys "^a"; Set-Clipboard $w; Keys "^v"; Zz 1.2; "-- typed $w"; Words | ? { $_ -match '^(Button|ListItem|Custom|Text) (7|8|9)\d\d,' -and $_ -match 'Call:|Teams|Zoom|Meet|zoom|Nothing|Look in' } | Select -First 16; WinShot ("typed-"+($w -replace ' ','-')) }
Keys "{ESC}"; Zz .5; Keys "{ESC}"; Zz .5; WinShot closed
