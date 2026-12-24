# limit=140
$d="$DATA\pc\deck.json"; function D { $j=Get-Content $d -Raw | ConvertFrom-Json; ($j.profiles | % { "$($_.name): " + (($_.pages | % { "$($_.name)=$($_.keys.Count)" }) -join ", ") }) -join " / " }
"at first: $(D)"; Front; Tap "Back up now"; Zz 1.5; Shot backed; Words | ? { $_ -match "2026|Restore|Delete" }
Keys "^2"; Zz 1; Tap "Edit deck"; Zz 1; Tap "New page"; Zz .8; Tap "Streaming keys"; Zz 1.5; Tap "Done"; Zz 1.5; "changed: $(D)"
Keys "^k"; Zz .8; Keys "backup{ENTER}"; Zz 1.8; Tap "Restore…"; Zz 1.2; Shot ask; Words | ? { $_ -match " (\d{3,4}),(\d+) " -and [int]$Matches[1] -gt 600 } | select -Last 14
