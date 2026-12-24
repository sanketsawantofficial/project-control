# limit=100
Get-Content C:\rtmp.txt -Tail 3; Keys "^1"; Zz .8; Words | ? { $_ -match "Button" } | select -Last 8; Tap "Panic"; Zz 1.5; Shot panic; Words | ? { $_ -match "Text|Button" } | select -Skip 14 -First 40; Zz 2; Tap "Undo"; Zz 1.5; Shot undo
