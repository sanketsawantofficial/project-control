# limit=300
Front; Wheel 1324 800 -5; Click 1312 700; Zz .3; $e=Find "Find a step"; $r=$e.Current.BoundingRectangle; Click ([int]($r.X+90)) ([int]($r.Y+18)); Type "gameplay"; Zz .8; WinShot findstep; Keys "{ENTER}"; Zz .8; WinShot step1; Words | Select -Skip 62
Tap "Done" 1 Button; Zz .5; Tap "Try it now" 2 Button; Zz 2; WinShot ran; Obs GetRecordStatus '{}' GetCurrentProgramScene '{}'; Words | sls "Recent" -Context 0,6
