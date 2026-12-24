# limit=140
Keys "{ESC}"; Zz .7; Keys "{ESC}"; Zz .7; Front; Zz .4; $f="$env:USERPROFILE\Documents\locked.json"
Tap "Every deck"; Zz 2.5; Set-Clipboard $f; Keys "^a"; Keys "^v"; Keys "{ENTER}"; Zz 2.5; Shot saved
if(Test-Path $f){ "locked: $((Get-Item $f).Length)"; (Get-Content $f -Raw).Substring(0,90) }
Click 1390 356; Zz .2; Keys "^a"; Keys "wrong-pass-1"; Zz .3; Tap "Choose a file…"; Zz 2.5; Set-Clipboard $f; Keys "^v"; Keys "{ENTER}"; Zz 2; Shot wrong
Click 1390 356; Zz .2; Keys "^a"; Keys "pass-for-9"; Zz .3; Tap "Choose a file…"; Zz 2.5; Set-Clipboard $f; Keys "^v"; Keys "{ENTER}"; Zz 2; Shot asked; Words | ? { $_ -match " (\d{3,4}),(\d+) " -and [int]$Matches[1] -gt 600 } | select -Last 12
