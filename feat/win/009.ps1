# limit=60
Get-Process deck-app -EA 0 | Stop-Process -Force; Zz 1; node "$env:GITHUB_WORKSPACE\feat\mkdeck.cjs" "$DATA\pc"; Start-Process C:\t\rel\deck-app.exe; Zz 7; WinShot app; Words | select -First 60
