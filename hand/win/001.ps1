# limit=900
# As a person who has beta.10: install it, make a deck of their own, look for updates
try { Set-DisplayResolution -Width 1920 -Height 1080 -Force } catch { "$_" }
Get-ChildItem C:\t -Recurse -File -Include *.exe | % { "$($_.FullName) $($_.Length)" }
Start-Process (Get-Item C:\t\b10\*.exe).FullName -ArgumentList "/VERYSILENT","/NORESTART"; Zz 15; if(!(App)){Start-Process "$APPDIR\deck-app.exe" -WorkingDirectory $APPDIR; Zz 6}
Front; $null=Tap "Skip setup"; Zz 1.5; WinShot b10; Words | sls "Version"
