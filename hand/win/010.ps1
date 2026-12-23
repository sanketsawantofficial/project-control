# limit=230
# drop-down by keys, a name typed twice, a deck template in one click
Front; Tap "Deck" 1 TabItem; Zz .8; Tap "Edit deck"; Zz .8; Tap "BRB" 1 Button; Zz .8
$r=((All (App).Id | ? { $_.Current.ControlType.ProgrammaticName -like "*Edit" -and $_.Current.Name -like "Name*" }) | Select -First 1).Current.BoundingRectangle; Click ([int]($r.X+$r.Width/2)) ([int]($r.Y+$r.Height/2)); Keys "^a"; Keys "Tea Time"; Zz .4; Keys "{ENTER}"; Zz .6; (gc $DATA\pc\deck.json -Raw | ConvertFrom-Json).profiles[0].pages[0].keys[1].label
$b=(All (App).Id | ? { $_.Current.ControlType.ProgrammaticName -like "*ComboBox" -and !$_.Current.IsOffscreen }) | Select -First 1; $r=$b.Current.BoundingRectangle; "$($b.Current.Name)"; $b.SetFocus(); Zz .3; Keys "{ENTER}"; Zz .6; WinShot list; Keys "{DOWN}{DOWN}"; Zz .3; WinShot down; Keys "{ENTER}"; Zz .8; WinShot chosen; (gc $DATA\pc\deck.json -Raw | ConvertFrom-Json).profiles[0].pages[0].keys[1].action | ConvertTo-Json -Compress
"-- new deck"; if(Find "Close" 1 Button){Tap "Close" 1 Button; Zz .5}; Tap "New deck" 1 Button; Zz 1; WinShot newdeck; Words | Select -Last 26
