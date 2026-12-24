# limit=120
Start-Process C:\second\pc\target\release\deck-app.exe; Zz 7; Front; Keys "^1"; Zz 1; Shot home; Words | ? { $_ -match "Mic|Go live|ready" } | select -First 14
Click 1148 643; Zz 1.2; Shot ask; Tap "Go live anyway"; Zz 6; Keys "^4"; Zz 1; Shot stats; Keys "^1"; Zz 1; Tap "End stream"; Zz 1; Shot end; Words | ? { $_ -match "stream|Not now" } | select -Last 6
