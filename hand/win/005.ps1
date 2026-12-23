# limit=300
Front; Tap "Done" 1 Button; Zz 1; WinShot deck; Tap "Phones" 1 TabItem; Zz 1; $k=(gc $DATA\pc\deck.json -Raw | ConvertFrom-Json); $k.profiles | % { "$($_.name): $(($_.pages | % { "$($_.name)=$(@($_.keys).label -join ',')" }) -join ' | ')" }
"app: $((App).Id)"; copy $DATA\pc\deck.json C:\t\deck-b10.json
