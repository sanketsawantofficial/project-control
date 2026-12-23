# limit=230
Front; Shot all; "vis"; Tap "Deck" 1 TabItem; Zz .8; if(!(Find "Add a key")){Tap "Edit deck" 1 Button; Zz .8}; "-- list by keys"; Tap "Gameplay" 1 Button; Zz .8; WinShot picked
function Cb { (All (App).Id | ? { $_.Current.ControlType.ProgrammaticName -like "*ComboBox" -and !$_.Current.IsOffscreen }) | Select -First 1 }
$b=Cb; $r=$b.Current.BoundingRectangle; "$($b.Current.Name)"; Click ([int]($r.X+$r.Width/2)) ([int]($r.Y+$r.Height/2)); Zz .7; WinShot list; Keys "{DOWN}"; Zz .3; WinShot down; Keys "{ENTER}"; Zz .8; WinShot chosen; (gc $DATA\pc\deck.json -Raw | ConvertFrom-Json).profiles[0].pages[0].keys[3].action | ConvertTo-Json -Compress
"-- new deck"; $n=(Find "Close Gameplay"); if($n){$q=$n.Current.BoundingRectangle; Click ([int]($q.X+20)) ([int]($q.Y+20)); Zz .8}; Tap "New deck" 1 Button; Zz 1.2; WinShot newdeck; Words | sls "Button" | Select -Last 24
