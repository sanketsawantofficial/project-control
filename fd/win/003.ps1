# limit=280
"=== old Teams keys"; Front; Tap "Teams" 1 TabItem; Zz .8
Open-Call "ms-teams" "Weekly call | Microsoft Teams"
foreach($k in "T mute","T camera","T hand","T share","T leave"){ Press-Key $k "ms-teams" }
Close-Call "ms-teams"
"=== old Meet keys"; Front; Tap "Meet" 1 TabItem; Zz .8
Open-Call "chrome" "Meet - abc-defg-hij - Google Chrome"
foreach($k in "M mute","M camera","M hand","M chat"){ Press-Key $k "chrome" }
Close-Call "chrome"
"=== the PowerPoint deck's keys"; Front; Tap "Slides" 1 TabItem; Zz .8
Open-Call "powerpnt" "Talk.pptx - PowerPoint"
foreach($k in "Start","Next"){ Press-Key $k "powerpnt" }
Close-Call "powerpnt"
WinShot end
