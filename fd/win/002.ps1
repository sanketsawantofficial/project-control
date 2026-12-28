# limit=280
"=== old Zoom keys in the new app, with a Zoom meeting open"
Front; Tap "Deck" 1 TabItem; Zz 1; $null=Tap "Got it"; Tap "Zoom" 1 TabItem; Zz .8; WinShot zoom
Open-Call "zoom" "Zoom Meeting"
foreach($k in "Z mute","Z camera","Z hand","Z share","Z chat","Z leave","Z both"){ Press-Key $k "zoom" }
WinShot zoom-after; Words | ? { $_ -like 'Button*' -or $_ -like 'Text*' } | Select -First 60
Close-Call "zoom"
