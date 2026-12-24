# limit=110
Front; Keys "^k"; Zz .8; Keys "backup{ENTER}"; Zz 1.8; Tap "Make a picture…"; Zz 2.5; Shot picture; Keys "{ENTER}"; Zz 2.5; Shot saved
Tap "Save logs…"; Zz 2.5; Shot logs; Keys "{ENTER}"; Zz 3; Shot logsaved
Get-ChildItem $env:USERPROFILE\Documents,$env:USERPROFILE\Pictures,$env:USERPROFILE\Downloads,$env:USERPROFILE\Desktop,$DATA\pc -File -ea 0 | ? { $_.LastWriteTime -gt (Get-Date).AddMinutes(-3) } | % { "$($_.FullName) $($_.Length)" }
