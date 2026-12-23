# limit=300
Get-Process msedge -EA SilentlyContinue | ? { $_.CommandLine -like '*C:\t\edge*' } | Stop-Process -Force; Front; Tap "Done" 1 Button; Zz .3; Tap "Settings"; Zz .5; Tap "Remove and reset" 1 Button; Zz .5; Tap "Start over" 1 Button; Zz .8; WinShot ask; Words | select -last 10
