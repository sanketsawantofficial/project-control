# limit=300
function Up { if(!(App)){ $s=(gc $DATA\pc\crash.txt -EA SilentlyContinue | select -Skip 2) -join ' '; "   >>> CRASHED: $s"; Start-Process "$APPDIR\deck-app.exe"; Zz 5; Front; Zz .5; $null=Tap "Not now"; Zz .4 } else {"   >>> still running"} }
Remove-Item $DATA\pc\crash.txt -EA SilentlyContinue; Start-Process "$APPDIR\deck-app.exe"; Zz 5; Front
"-- guide"; $null=Tap "Settings"; Zz .5; $null=Tap "About" 1 Button; Zz .6; Tap "Guide"; Zz 1.5; Up
"-- start with windows"; $null=Tap "Settings"; Zz .5; Tap "Starting and updates" 1 Button; Zz .6; Click 1535 553; Zz 1.5; WinShot sww; Up
"-- windows settings"; $null=Tap "Settings"; Zz .5; $null=Tap "Safety" 1 Button; Zz .5; Wheel 1200 700 -10; Zz .4; Tap "Open Windows settings"; Zz 1.5; Up
"-- help website"; $null=Tap "Home"; Zz .5; Keys "{F1}"; Zz 1; WinShot help; Tap "More on the website"; Zz 1.5; Up
"-- sounds"; $null=Tap "Sounds"; Zz .8; WinShot sounds; Words | Select -Skip 40
