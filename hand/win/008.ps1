# limit=300
$ProgressPreference="SilentlyContinue"
if(!(App)){Start-Process "$APPDIR\deck-app.exe" -WorkingDirectory $APPDIR; Zz 6}; "beta.10 running again after the crash: $((App).Id)"; Front; Zz 1; WinShot b10
$s=(Get-Item C:\t\b11\*setup*.exe).FullName; Start-Process $s; Zz 8; Shot setup1
$p=Get-Process | ? { $_.MainWindowTitle -like "*Setup*" }; $p | % { "$($_.ProcessName) $($_.MainWindowTitle)"; Words $_.Id }
