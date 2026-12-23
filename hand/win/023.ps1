# limit=120
Get-Process deck-app | Stop-Process -Force; Zz 1; Start-Process "$APPDIR\unins000.exe"; Zz 3; Shot un1; Keys "%y"; Zz 8; Shot un2; Keys "{ENTER}"; Zz 2; Shot un3; "data kept: $(Test-Path $DATA\pc\deck.json)"
