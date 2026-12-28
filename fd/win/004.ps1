# limit=280
"=== the Call keys, in each app alone"
Front; Tap "Calls" 1 TabItem; Zz .8; WinShot calls
$keys="C mute","C camera","C hand","C share","C chat","C leave"
Open-Call "zoom" "Zoom Meeting"; foreach($k in $keys){ Press-Key $k "zoom" }; Close-Call "zoom"
Open-Call "ms-teams" "Weekly call | Microsoft Teams"; foreach($k in $keys){ Press-Key $k "ms-teams" }; Close-Call "ms-teams"
Open-Call "chrome" "Meet - abc-defg-hij - Google Chrome"; foreach($k in $keys){ Press-Key $k "chrome" }; Close-Call "chrome"
