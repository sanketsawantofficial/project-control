# limit=300
Front; Tap "Safety" 1 Button; Zz .6; Wheel 900 600 -10; Zz .5; WinShot safetydown; Words | sls "OBS to try|Hears|Quiet"
Tap "Backups" 1 Button; Zz .6; Tap "Back up now"; Zz 1; Wheel 900 600 -10; Zz .5; WinShot backups; Get-Date; (Get-TimeZone).Id
Tap "Test report" 1 Button; Zz .6; Click 1175 220; Zz .8; WinShot testreport
Tap "Shortcuts" 1 Button; Zz .5; Wheel 900 600 -20; Zz .5; WinShot shortcuts; Wheel 900 600 20; Tap "Ctrl+Alt+P"; Zz .8; WinShot shortcutpress; Keys "{ESC}"; Zz .5; WinShot afteresc
Tap "About" 1 Button; Zz .5; Tap "What's new"; Zz 1; WinShot whatsnew; Keys "{ESC}"; Zz .5; Tap "Report a problem"; Zz 1; WinShot report; Words | Select -Last 25
