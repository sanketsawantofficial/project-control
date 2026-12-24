# limit=70
Front; Tap "Save logs…"; Zz 3; Shot logs; Get-Process | ? { $_.MainWindowTitle } | % { "$($_.ProcessName) | $($_.MainWindowTitle)" }; Keys "{ENTER}"; Zz 3; Shot saved
Get-ChildItem $env:USERPROFILE -Recurse -Depth 2 -File -ea 0 | ? { $_.LastWriteTime -gt (Get-Date).AddMinutes(-1) -and $_.FullName -notmatch "AppData" } | % { "$($_.FullName) $($_.Length)" }
