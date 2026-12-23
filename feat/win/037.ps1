# limit=200
Front; Tap "Routines" 1 TabItem; Zz 1.2; $null=Tap "Got it"; WinShot routines
$e=Find "When my break scene goes on air, mute every mic" 1 Button; if($e){$e.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()}; Zz 1.5
Obs SetCurrentProgramScene '{"sceneName":"BRB"}'; Zz 2.5; WinShot ran; Words | sls "break|BRB|mic|Mic|step|muted" | select -First 12; Obs SetCurrentProgramScene '{"sceneName":"Gameplay"}'
"== shut down through the button itself"; Tap "Deck" 1 TabItem; Zz 1; Tap "Check" 1 TabItem; Zz .6; Tap "PC" 1 TabItem; Zz .8
$b=Find "Shut down" 1 Button; $p=$b.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern); $p.Invoke(); Zz 2; $p.Invoke(); Zz 2; "after two presses: $(shutdown /a 2>&1)"
