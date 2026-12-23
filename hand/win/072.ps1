# limit=300
Front; Keys "{ESC}"; Zz .5; WinShot now; Tap "When" 1 ComboBox; Zz .4; WinShot when; Zz .5; Keys "{ESC}"; Zz .4
$c=Find "Add a step" 1 ComboBox; $r=$c.Current.BoundingRectangle; $x=[int]($r.X+$r.Width/2); $y=[int]($r.Y+$r.Height/2); "$x $y"; Click $x $y; Zz .3; WinShot add; Zz .5; WinShot add2; Click $x ($y-60); Zz .5; WinShot add3
Keys "{ESC}"; Tap "Settings" ; Zz .6; Tap "Starting and updates" 1 Button; Zz .4; Tap "When you close" 1 ComboBox; Zz .4; WinShot closecombo; Keys "{ESC}"
