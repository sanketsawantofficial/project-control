# limit=100
Tap "Go live anyway"; Zz .8; Shot starting; Zz 6; Shot live; Words | ? { $_ -match "^Text|Button" } | select -First 60; Zz 25; Shot live30; Keys "^4"; Zz 1; Shot stats
