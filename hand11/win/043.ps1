# limit=100
Click 1000 500; Keys "^1"; Zz .8; Keys "^k"; Zz .8; Keys "end stream"; Zz 1; Shot find; Words | ? { $_ -match "ListItem|Button" } | select -Last 8
