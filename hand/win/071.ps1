# limit=300
function Ty([string]$t){ Set-Clipboard $t; Keys "^v" }
Front; Keys "{ESC}"; Tap "Got it"; Tap "Routines"; Zz .4; Tap "New routine" 1 Button; Zz .6; Wheel 1324 800 -5; Zz .4; Tap "Add a step" 1 ComboBox; Zz 1; WinShot open; Shot full; Keys "{DOWN}{DOWN}{ENTER}"; Zz .8; WinShot chosen; Words | Select -Skip 66
$e=Find "Find a step"; $r=$e.Current.BoundingRectangle; Click ([int]($r.X+90)) ([int]($r.Y+18)); Ty "gamepl"; Zz .5; Tap "Add a step" 1 ComboBox; Zz 1; WinShot filt; Keys "{DOWN}{ENTER}"; Zz .8; WinShot chosen2
Tap "Done" 1 Button; Zz .5; Keys "{F1}"; Zz .8; WinShot f1; Keys "^1"; Zz .6; WinShot ctrl1
