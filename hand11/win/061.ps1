# limit=60
Get-ChildItem $DATA -Recurse -File | ? { $_.Name -match "deck" } | % { "$($_.FullName) $($_.LastWriteTime.ToString('HH:mm:ss')) " + ([regex]::Match((Get-Content $_.FullName -Raw),'"textSize": *\d+').Value) }
