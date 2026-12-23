# limit=230
Front; Tap "Show plan" 1 TabItem; Zz .8; Tap "Just chatting" 1 Button; Zz 1; WinShot plan; Words | sls "ComboBox"
"-- backups"; $null=Tap "Settings" 1 TabItem; Zz .7; Tap "Backups" 1 Button; Zz .8; WinShot backups; Words | sls ":\d\d|AM|PM" | Select -First 8; gci $DATA\pc\backups | Select -Last 3 | % { "$($_.Name) $($_.LastWriteTime)" }; (Get-TimeZone).Id
"-- mini deck"; Tap "Games and keys" 1 Button; Zz .2; $null=Tap "Phones and devices" 1 Button; Zz .8; Words | sls "Mini"; Tap "Mini deck" 1 Button; Zz 2; Shot mini; foreach($w in Wins (App).Id){ "$($w.Current.Name) $($w.Current.BoundingRectangle)" }
