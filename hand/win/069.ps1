# limit=300
function Ty([string]$t){ Set-Clipboard $t; Keys "^v" }
Front; Tap "Home"; Zz .5; Keys "^k"; Zz 1; WinShot ck; FrontName; Click 900 187; Zz 1; WinShot click; Ty "panic"; Zz .8; WinShot panic; Words | Select -Last 14; Keys "^a"; Ty "zzzz"; Zz .6; WinShot none; Keys "^a"; Ty "dark"; Zz .6; WinShot dark; Keys "{ENTER}"; Zz .8; WinShot darkgo; Keys "{ESC}"; Zz .3
Tap "Routines"; Zz .4; Tap "New routine" 1 Button; Zz .6; Wheel 1324 800 -5; Zz .3;$e=Find "Find a step"; $r=$e.Current.BoundingRectangle; Click ([int]($r.X+90)) ([int]($r.Y+18)); Ty "gameplay"; Zz .5; Tap "Add a step"; Zz .8; WinShot steplist; Keys "{DOWN}{ENTER}"; Zz .8; WinShot chosen; Words | Select -Skip 66
