# limit=120
Tap "Deck" 1 TabItem; Zz .8; WinShot deck; $null=Tap "Settings"; Zz .7; Tap "Games and keys" 1 Button; Zz .8; Words | sls "Mini"; Tap "Mini deck" 1 Button; Zz 2; Shot mini; foreach($w in Wins (App).Id){ "$($w.Current.Name) $($w.Current.BoundingRectangle)" }
