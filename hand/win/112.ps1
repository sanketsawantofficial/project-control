# limit=300
Front; Tap "Got it"; Tap "Deck" 1 TabItem; Zz .8; WinShot b9deck; $a=gc $DATA\pc\deck.json -Raw; "before: $($a.Length) chars, keys $(([regex]::Matches($a,'"label"')).Count)"
Start-Process C:\t\b10\KreZ-Control-setup-1.0.0-beta.10.exe; Zz 4; Shot over; Get-Process | ? { $_.MainWindowTitle -like "*Setup*KreZ*" -or $_.ProcessName -like "KreZ*setup*" } | % { "$($_.ProcessName) '$($_.MainWindowTitle)'" }
