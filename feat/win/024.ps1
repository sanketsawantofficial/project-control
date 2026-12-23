# limit=240
# The Windows page: each opens something of Windows' own
Front; Zz .3; $null=Tap "Windows" 1; Zz .8
Try-Key "Bigger" 3; Shot magnified; Get-Process magnify -EA 0 | % { "Magnifier runs" }; Front; Try-Key "Magnifier off" 2; if(!(Get-Process magnify -EA 0)){"Magnifier closed"}
Try-Key "Quick settings" 2; Shot quick; Keys "{ESC}"; Front; Try-Key "Notifications" 2; Shot notif; Keys "{ESC}"; Front
Try-Key "Second screen" 2; Shot second; Keys "{ESC}"; Front
Try-Key "Task Manager" 4; Get-Process taskmgr -EA 0 | % { "Task Manager runs" }; Shot taskmgr; Get-Process taskmgr -EA 0 | Stop-Process -Force; Front
Try-Key "Narrator" 4; Get-Process narrator -EA 0 | % { "Narrator runs" }; Shot narrator; Front; Try-Key "Narrator" 3; if(!(Get-Process narrator -EA 0)){"Narrator closed"}
Try-Key "Record screen" 3; Shot record; Keys "{ESC}"; Front; Try-Key "Captions" 2; Try-Key "Voice typing" 2; Shot voice; Keys "{ESC}"
