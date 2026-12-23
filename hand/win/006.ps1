# limit=200
function Up { "   app running: $([bool](App))"; if(!(App)){ gc $DATA\pc\crash.txt -EA SilentlyContinue; Start-Process "$APPDIR\deck-app.exe"; Zz 5 }; Get-Process chrome,msedge,firefox,SystemSettings -EA SilentlyContinue | ? {$_.MainWindowTitle} | % { "   opened: $($_.ProcessName) $($_.MainWindowTitle)"; Stop-Process $_ -Force }; Zz .7; Front }
Up
"-- what's new"; $null=Tap "Settings"; Zz .7; $null=Tap "About" 1 Button; Zz .7; Tap "What's new" 1 Button; Zz 3; Up
"-- guide"; $null=Tap "Settings"; Zz .7; $null=Tap "About" 1 Button; Zz .7; Tap "Guide"; Zz 3; Up
"-- windows settings"; $null=Tap "Settings"; Zz .7; $null=Tap "Safety" 1 Button; Zz .7; Wheel 1200 700 -10; Zz .6; Tap "Open Windows settings"; Zz 3; Up
"-- start with windows"; $null=Tap "Settings"; Zz .7; $null=Tap "Starting and updates" 1 Button; Zz .8; Tap "Start with Windows" 1 Button; Zz 2; WinShot sww; Words | sls "Start with"; reg query HKCU\Software\Microsoft\Windows\CurrentVersion\Run; Up
"-- help, more on the website"; $null=Tap "Home" 1 TabItem; Zz .7; Keys "{F1}"; Zz 1; WinShot help; Tap "More on the website"; Zz 3; Up
"-- into my mic"; $null=Tap "Sounds" 1 TabItem; Zz .9; WinShot sounds; Words | sls "Button|CheckBox" | Select -Last 14
