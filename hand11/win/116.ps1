# limit=140
$d="$DATA\pc\deck.json"; function D { $j=Get-Content $d -Raw | ConvertFrom-Json; ($j.profiles | % { "$($_.name): " + (($_.pages | % { "$($_.name)=$($_.keys.Count)" }) -join ", ") }) -join " / " }
Keys "{ESC}"; Zz 1; Front; Zz .4; Click 1390 356; Zz .3; Keys "pass-for-9"; Zz .4; Shot typed; Tap "Every deck"; Zz 2.5; Set-Clipboard "$env:USERPROFILE\Documents\locked.json"; Keys "^a^v{ENTER}"; Zz 2.5; Shot saved
$f="$env:USERPROFILE\Documents\locked.json"; if(Test-Path $f){ "locked: $((Get-Item $f).Length)"; (Get-Content $f -Raw).Substring(0,90) }
Click 1390 356; Zz .2; Keys "^a"; Keys "wrong-pass-1"; Zz .3; Tap "Choose a file…"; Zz 2.5; Set-Clipboard $f; Keys "^v{ENTER}"; Zz 2; Shot wrong
Click 1390 356; Zz .2; Keys "^a"; Keys "pass-for-9"; Zz .3; Tap "Choose a file…"; Zz 2.5; Set-Clipboard $f; Keys "^v{ENTER}"; Zz 2; Shot asked; Words | ? { $_ -match " (\d{3,4}),(\d+) " -and [int]$Matches[1] -gt 600 } | select -Last 12
