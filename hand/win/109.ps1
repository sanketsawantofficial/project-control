# limit=300
$k=gci HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall,HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall -EA SilentlyContinue | gp | ? DisplayName -like "*KreZ*"; $k | % { "$($_.DisplayName) | $($_.DisplayVersion) | $($_.Publisher) | $($_.UninstallString)" }
$h=(Get-FileHash $DATA\pc\deck.json).Hash; Start-Process ($k[0].UninstallString.Trim('"')); Zz 3; Shot un1; $p=Get-Process | ? { $_.MainWindowTitle -like "*KreZ*" -or $_.ProcessName -like "_iu*" -or $_.ProcessName -like "unins*" }; $p | % { "$($_.ProcessName) '$($_.MainWindowTitle)'"; Words $_.Id }
