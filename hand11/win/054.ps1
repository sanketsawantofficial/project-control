# limit=100
App | Stop-Process; Zz 1; if(!(Test-Path "$DATA.keep")){ Rename-Item $DATA "$DATA.keep" }
New-Item -Force HKCU:\Software\Microsoft\Accessibility | Out-Null; Set-ItemProperty HKCU:\Software\Microsoft\Accessibility TextScaleFactor 150 -Type DWord
Start-Process C:\second\pc\target\release\deck-app.exe; Zz 8; Front; Shot first; Get-ChildItem $DATA -Recurse -File | select -First 12 | % { $_.Name }; Get-ChildItem $DATA -Recurse -Filter *.json | % { "$($_.Name): " + ((Get-Content $_.FullName -Raw) -match '"textSize": *\d+' | % { $Matches[0] }) }
