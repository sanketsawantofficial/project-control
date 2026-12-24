# limit=120
$f="$env:USERPROFILE\Documents\locked.json"; $g="$env:USERPROFILE\Documents\locked"
Front; Tap "Every deck"; Zz 2.5; Set-Clipboard $f; Keys "^a"; Keys "^v"; Keys "{ENTER}"; Zz 2.5; Shot saved
Get-ChildItem $env:USERPROFILE\Documents -File | % { "$($_.Name) $($_.Length)" }; if(Test-Path $f){ (Get-Content $f -Raw).Substring(0,90) }
Click 1390 356; Zz .2; Keys "^a"; Keys "wrong-pass-1"; Zz .3; Tap "Choose a file…"; Zz 2.5; Set-Clipboard $f; Keys "^v"; Keys "{ENTER}"; Zz 2; Shot wrong
Click 1390 356; Zz .2; Keys "^a"; Keys "pass-for-9"; Zz .3; Tap "Choose a file…"; Zz 2.5; Set-Clipboard $f; Keys "^v"; Keys "{ENTER}"; Zz 2; Shot asked; Words | ? { $_ -match " (\d{3,4}),(\d+) " -and [int]$Matches[1] -gt 600 } | select -Last 12
