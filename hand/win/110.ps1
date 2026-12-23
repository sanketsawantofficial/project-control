# limit=300
$id=(Get-Process _unins.tmp).Id; Click 1036 596; Zz 4; Shot un2; Get-Process | ? { $_.ProcessName -like "*unins*" } | % { Words $_.Id }; "data kept: $(Test-Path $DATA\pc\deck.json); app folder: $(Test-Path $APPDIR)"
