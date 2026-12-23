# limit=300
Front; Tap "Keep running" 1 Button; Zz 1.2; Shot tray; Keys "^%k"; Zz 1.2; Shot mini2; Get-Process deck-app | % { $_.MainWindowTitle }; Words | select -first 30; Obs SetCurrentProgramScene '{"sceneName":"Gameplay"}'; Click 1775 960; Zz .6; Shot minitap; Obs GetCurrentProgramScene '{}'
