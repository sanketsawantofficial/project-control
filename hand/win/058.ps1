# limit=300
function Up { if(!(App)){ $s=(gc $DATA\pc\crash.txt -EA SilentlyContinue | select -Skip 2) -join ' '; "   >>> CRASHED: $s"; Start-Process "$APPDIR\deck-app.exe"; Zz 5; Front; Zz .5; $null=Tap "Not now"; Zz .4 } else {"   >>> still running"} }
Front; $null=Tap "Settings"; Zz .5; $null=Tap "Starting and updates" 1 Button; Zz .6; Tap "Start with Windows" 1 Button; Zz 1.5; if(App){WinShot sww}; Up
$null=Tap "Settings"; Zz .5;$null=Tap "Starting and updates" 1 Button; Zz .5;  Tap "Check for updates" 1 Button; Zz 3; if(App){WinShot upd;Words | sls "pdate"}; Up
$null=Tap "Sounds"; Zz .5; Click 1521 287; Zz 1; WinShot soundset; Words | Select -Skip 60
