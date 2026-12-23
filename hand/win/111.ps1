# limit=300
Get-Process _unins.tmp -EA SilentlyContinue | Stop-Process -Force
$d="$DATA\pc"; Rename-Item $DATA "$DATA-old" -EA SilentlyContinue
Start-Process C:\t\b9\KreZ-Control-setup-1.0.0-beta.9.exe "/SILENT" -Wait; Zz 2; if(!(App)){Start-Process "$APPDIR\deck-app.exe"}; Zz 5; Front; WinShot b9start; Tap "Skip setup"; Zz 1.5; WinShot b9; Words | sls "Version"
