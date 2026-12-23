# limit=100
dir $DATA -Recurse -File | % { "$($_.FullName) $($_.Length)" }; Get-ChildItem $DATA -Recurse -Include *.log,*.txt | % { "== $($_.Name)"; Get-Content $_ -Tail 25 }
