# limit=280
1..26 | % { if((Get-Content C:\build.txt -Tail 1) -match "done"){ return }; Zz 10 }; Get-Content C:\build.txt | ? { $_ -notmatch "deck-app@" } | Select -Last 6; ls C:\second\pc\target\release\*.exe -ea 0 | % { "$($_.Name) $([int]($_.Length/1MB)) MB" }
