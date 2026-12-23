# limit=300
# Setup with the keyboard only
Front; Zz .5; "== welcome"; Tabs 6; WinShot k1
1..6 | % { $f=Fo; if($f -notlike "*Get started*"){ Keys "{TAB}" } }; Fo; Keys "{ENTER}"; Zz 1.2; WinShot uses; "== uses"; Tabs 14; Words | sls "Button|Check" 
