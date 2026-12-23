# limit=300
Front; Tap "Open my deck" 1 Button; Zz 2; WinShot deck; Words | select -skip 36 | select -first 40
"--- quit"; Get-Process deck-app | Stop-Process -Force; Zz 1
gci C:\t -Recurse -Filter "*.exe" -EA SilentlyContinue | % { "$($_.FullName) $($_.Length)" }
