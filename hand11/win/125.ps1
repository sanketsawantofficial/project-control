# limit=60
"running: $(@(App).Count)"; Get-WinEvent -FilterHashtable @{LogName='Application';StartTime=(Get-Date).AddMinutes(-6)} -ea 0 | ? { $_.Message -match "deck-app" } | select -First 3 | % { $_.TimeCreated; ($_.Message -split "`n")[0..12] }
Get-ChildItem $DATA\pc,$DATA -File | sort LastWriteTime -desc | select -First 6 | % { "$($_.FullName) $($_.Length) $($_.LastWriteTime)" }; Get-ChildItem $DATA -Recurse -Filter "*crash*" | % { $_.FullName; Get-Content $_.FullName -Tail 25 }
