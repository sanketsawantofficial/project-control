# limit=150
Front; Keys "^k"; Zz .8; Keys "show plan{ENTER}"; Zz 1.5; Shot plan; Words | ? { $_ -match " (\d{3,4}),(\d+) " -and [int]$Matches[1] -gt 560 -and [int]$Matches[2] -gt 150 } | select -First 50
Keys "^k"; Zz .8; Keys "giveaway{ENTER}"; Zz 1.5; Shot giveaway; Words | ? { $_ -match " (\d{3,4}),(\d+) " -and [int]$Matches[1] -gt 560 -and [int]$Matches[2] -gt 150 } | select -First 50
