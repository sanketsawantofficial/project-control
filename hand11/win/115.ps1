# limit=140
$d="$DATA\pc\deck.json"; function D { $j=Get-Content $d -Raw | ConvertFrom-Json; ($j.profiles | % { "$($_.name): " + (($_.pages | % { "$($_.name)=$($_.keys.Count)" }) -join ", ") }) -join " / " }
"before: $(D)"; Front; Keys "^k"; Zz .6; Keys "backup{ENTER}"; Zz 1.8; Wheel 1300 600 20; Zz .5
Click 1360 264; Zz .3; Keys "pass-for-9"; Zz .4; Shot typed; Tap "The deck in use"; Zz 2.5; Keys "{ENTER}"; Zz 2.5; Shot saved
$f=Get-ChildItem $env:USERPROFILE\Documents | sort LastWriteTime | select -Last 1; "$($f.Name) $($f.Length)"; (Get-Content $f.FullName -Raw).Substring(0,120)
Tap "Choose a file…"; Zz 2.5; Type $f.FullName; Keys "{ENTER}"; Zz 2.5; Shot asked; Words | ? { $_ -match " (\d{3,4}),(\d+) " -and [int]$Matches[1] -gt 600 } | select -Last 16
