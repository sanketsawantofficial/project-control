# limit=300
function Up { if(!(App)){ $s=(gc $DATA\pc\crash.txt -EA SilentlyContinue | select -Skip 2) -join ' '; "   >>> CRASHED: $s"; Start-Process "$APPDIR\deck-app.exe"; Zz 5; Front; Zz .5; $null=Tap "Not now"; Zz .4 } else {"   >>> still running"} }
if(App){Front}else{Start-Process "$APPDIR\deck-app.exe"; Zz 5; Front}
$null=Tap "Settings"; Zz .5; $null=Tap "Starting and updates" 1 Button; Zz .6; Words | sls "Start with|Check for|title bar" ; Tap "Start with Windows" 1 CheckBox; Zz 1.5; WinShot sww; Up
$null=Tap "Starting and updates" 1 Button; Zz .5;  Tap "Check for updates" 1 CheckBox; Zz 3; WinShot upd; Up
$null=Tap "Sounds"; Zz .5; Tap "Settings" 2 Button; Zz 1; WinShot soundset; Words | Select -Last 25
