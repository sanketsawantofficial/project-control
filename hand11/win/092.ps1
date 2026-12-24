# limit=150
Get-Content C:\build.txt | sls "error|Finished|denied"
Rename-Item "$DATA\pc" "pc.keep92"; Start-Process C:\second\pc\target\release\deck-app.exe; Zz 9; Front; Shot first; Tap "Skip setup"; Zz 2.5; Shot skipped; Keys "^2"; Zz 1.5; Shot deck
Zz 1; $j=Get-Content "$DATA\pc\deck.json" -Raw | ConvertFrom-Json; $j.profiles | % { "$($_.name): " + (($_.pages | % { "$($_.name)=$($_.keys.Count)" }) -join ", ") }; "welcomed: $($j.welcomed)"; ($j.panic | ConvertTo-Json -Compress)
Keys "^k"; Zz .8; Keys "routines{ENTER}"; Zz 1.5; Tap "When my break scene goes on air, mute every mic"; Zz 1; Tap "When I go live, start recording"; Zz 1.2; Shot routines
