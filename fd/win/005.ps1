# limit=280
"=== what New deck and Add a key offer now"
Front; Tap "Edit deck" 1 Button; Zz 1.5; $null=Tap "Got it"; Tap "New deck" 1; Zz 1.5; WinShot newdeck; Words -all | ? { $_ -match 'Zoom|Teams|Meet|PowerPoint|Presenting|Office|Slack|Excel' }
Keys "{ESC}"; Zz .8; Tap "Add a key" 1; Zz 1.2; WinShot library
foreach($w in "zoom","teams","google meet","mute zoom"){ Keys "^a"; Type $w; Zz 1; "-- typed $w"; Words | ? { $_ -like 'Button*' -or $_ -like 'ListItem*' } | Select -Last 14; WinShot ("typed-"+($w -replace ' ','-')) }
Keys "{ESC}"; Zz .5
