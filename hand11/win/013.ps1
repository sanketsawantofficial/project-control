# limit=290
1..27 | % { if(!((Get-Content C:\build.txt -Tail 1) -match "done")){ Zz 10 } }
Get-Content C:\build.txt | ? { $_ -notmatch "deck-app@" } | Select -Last 3; ls C:\second\pc\target\release\*.exe -ea 0 | % { "$($_.Name) $([int]($_.Length/1MB)) MB" }
