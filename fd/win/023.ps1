# limit=280
"=== the new app: Meetings from New deck comes up with Zoom; Stats with a browser open"
Stop-Process -Name deck-app -Force; Zz 1; Start-Process C:\t\new\deck-app.exe; Zz 9; Tap "Deck"; Zz 1; Tap "Edit deck" 1 Button; Zz 1.2; Tap "New deck" 1 Button; Zz 1.2; Tap "Meetings:" 1 Button; Zz 2; WinShot added; Tap "Done" 1 Button; Zz 1.5; WinShot done
$j=Get-Content "$DATA\pc\deck.json" -Raw | ConvertFrom-Json; foreach($p in $j.profiles){ "$($p.name): $(@($p.pages).Count) pages, comes up with: $(@($p.switchWhen.apps) -join ', ')" }; "in use: $($j.activeProfile)"
"desk page: $(($j.profiles[-1].pages[1].keys.label) -join ', ')"
Open-Call "zoom" "Zoom Meeting"; Zz 6; $j=Get-Content "$DATA\pc\deck.json" -Raw | ConvertFrom-Json; "with Zoom in front, in use: $($j.activeProfile)"; Close-Call "zoom"; Zz 8; $j=Get-Content "$DATA\pc\deck.json" -Raw | ConvertFrom-Json; "Zoom closed, in use: $($j.activeProfile)"
Open-Call "chrome" "News - Google Chrome"; Front; Tap "Stats" 1 TabItem; Zz 6; Tap "Home" 1 TabItem; Zz .8; Tap "Stats" 1 TabItem; Zz 2; WinShot stats; Words | ? { $_ -like 'TabItem*' -or $_ -match 'open|call' } | Select -First 20; Tap "Meetings" 1 TabItem; Zz 2; WinShot stats-meetings; Words | ? { $_ -match 'open|call|Chrome' } | Select -First 8; Close-Call "chrome"
