# limit=300
Front; Tap "Routines"; Zz .4; if(!(Find "Add a step" 1 ComboBox)){Tap "New routine" 1 Button; Zz .6}; Wheel 1324 800 -6; Zz .4
$c=Find "Add a step" 1 ComboBox; $r=$c.Current.BoundingRectangle; $x=[int]($r.X+$r.Width/2); $y=[int]($r.Y+$r.Height/2); "$x $y"; Click $x $y; Zz .2; WinShot a; Zz 1; Words | sls "scene|Mute|step" ; Keys "{DOWN}"; Zz .4; WinShot down; Keys "{ENTER}"; Zz .6; WinShot enter; Words | Select -Skip 66 | select -first 12
Keys "{ESC}"; Zz .3; Keys "{ESC}"; "-- maximised"; [U]::ShowWindow((App).MainWindowHandle,3)|Out-Null; Zz 1; $c=Find "Add a step" 1 ComboBox; if($c){$r=$c.Current.BoundingRectangle; "$($r.X) $($r.Y)"; Click ([int]($r.X+$r.Width/2)) ([int]($r.Y+$r.Height/2)); Zz .5}; Shot max; Keys "{ESC}"; [U]::ShowWindow((App).MainWindowHandle,9)|Out-Null
