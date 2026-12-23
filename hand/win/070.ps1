# limit=300
function Ty([string]$t){ Set-Clipboard $t; Keys "^v" }
Front; $e=Find "Find a step"; $r=$e.Current.BoundingRectangle; Click ([int]($r.X+90)) ([int]($r.Y+18)); Keys "^a{DEL}"; Zz .3; Tap "Add a step" 1 ComboBox; Zz 1; WinShot nofilter; Words | Select -Last 25; Keys "{ESC}"; Zz .3; Click ([int]($r.X+90)) ([int]($r.Y+18)); Ty "scene"; Zz .4;  Tap "Add a step" 1 ComboBox; Zz 1; WinShot filtered; Keys "{ESC}"; Zz .4
Tap "Done" 1 Button; Zz .4; Keys "^k"; Zz 1; WinShot ck; Keys "{ESC}"; Tap "Routines"; Zz .4; Keys "^k"; Zz 1; WinShot ck2; Keys "{ESC}"; Tap "Stats"; Zz .4;Keys "^k"; Zz 1; WinShot ck3; Ty "panic"; Zz .8; WinShot panic; Keys "^a"; Ty "zzzz"; Zz .6; WinShot none; Keys "^a"; Ty "dark"; Zz .6; WinShot dark; Keys "{ENTER}"; Zz .8; WinShot darkgo; Keys "{ESC}"
