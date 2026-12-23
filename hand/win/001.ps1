# limit=900
Get-ChildItem C:\t -Recurse -File -Include *.exe | % { "$($_.FullName) $($_.Length)" }
try { Set-DisplayResolution -Width 1920 -Height 1080 -Force } catch { "$_" }
choco install obs-studio -y --no-progress | Select-Object -Last 2
[System.Windows.Forms.Screen]::PrimaryScreen.Bounds
Start-Process (Get-Item C:\t\b9\*.exe).FullName -ArgumentList "/VERYSILENT","/NORESTART" -Wait
"installed b9"; Start-Process "$APPDIR\deck-app.exe" -WorkingDirectory $APPDIR
Zz 6; Shot b9first; Words
