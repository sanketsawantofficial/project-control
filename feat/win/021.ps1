# limit=60
Front; $null=Tap "Deck" 1 TabItem; Zz 1; $null=Tap "Got it"; Zz .5; WinShot deck; Words | ? { $_ -match "^(Button|CheckBox)" } | select -First 50
