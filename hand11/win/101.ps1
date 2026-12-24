# limit=100
$d="$DATA\pc\deck.json"; function D { $j=Get-Content $d -Raw | ConvertFrom-Json; ($j.profiles | % { "$($_.name): " + (($_.pages | % { "$($_.name)=$($_.keys.Count)" }) -join ", ") }) -join " / " }
"before: $(D)"; Front; Tap "Restore"; Zz 2; Shot restored; "after: $(D)"; Words | ? { $_ -match "2026|Restore|Undo|back" }
Keys "^2"; Zz 1.2; Shot deck
