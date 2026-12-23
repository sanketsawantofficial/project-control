# limit=300
function Ty([string]$t){ Set-Clipboard $t; Keys "^v" }
Front; Tap "Routines"; Zz .4; Tap "New routine" 1 Button; Zz .6; Wheel 1324 800 -5; Zz .3;$e=Find "Find a step"; $r=$e.Current.BoundingRectangle; Click ([int]($r.X+90)) ([int]($r.Y+18)); Ty "gameplay"; Zz .8; WinShot findstep; Keys "{ENTER}"; Zz .8; WinShot step1; Words | Select -Skip 62
Tap "Done" 1 Button; Zz .5; Tap "Try it now" 2 ; Zz 2; WinShot ran; Obs GetCurrentProgramScene '{}'; Words | sls "Recent" -Context 0,6
Keys "^k"; Zz .8; WinShot find; Ty "panic"; Zz .8; WinShot findpanic; Words | Select -Last 20; Keys "^a"; Ty "zzzz"; Zz .6; WinShot findnone; Keys "^a"; Ty "dark"; Zz .6; WinShot finddark; Keys "{ESC}"; Zz .3
