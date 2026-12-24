# limit=100
Front; Keys "^k"; Zz .8; Keys "backup"; Zz .8; Shot found; Keys "{ENTER}"; Zz 1.8; Shot page; Words | ? { $_ -match " (\d{3,4}),(\d+) " -and [int]$Matches[1] -gt 700 -and [int]$Matches[2] -gt 150 } | select -First 45
