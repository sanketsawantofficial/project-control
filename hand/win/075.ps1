# limit=300
Obs StopRecord '{}'; Front; Keys "{ESC}"; $e=Find "Find a step"; if($e){$r=$e.Current.BoundingRectangle; Click ([int]($r.X+90)) ([int]($r.Y+18)); Set-Clipboard "scene"; Keys "^v"; Zz .5; Tap "Add a step" 1 ComboBox; Zz .5; WinShot scene; Words | Select -Last 12}
Keys "{ESC}"; Tap "Done" 1 Button; Zz .4; Tap "Deck"; Zz .6; Tap "Got it"; Tap "Edit deck"; Zz .8; WinShot edit; Words | Select -Skip 40
