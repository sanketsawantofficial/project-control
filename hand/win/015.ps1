Click 494 282; Zz .3; Click 794 799; Zz 1.5; "front $(FrontName)"; Shot en
Front; Zz .8; $e=Find "OBS's password"; $r=$e.Current.BoundingRectangle; Click ([int]$r.X+30) ([int]$r.Y+20); Keys "wrongpass"; Tap "Show OBS's password"; Zz .3; Tap "Use it"; Zz 4; Shot wrong 320 100 1280 800; Words | sls "754,"
Tap "Find it for me"; Zz 4; Shot found 320 100 1280 800; Words | sls "754,|Next|later"
Obs GetVersion '{}' GetSceneList '{}'
