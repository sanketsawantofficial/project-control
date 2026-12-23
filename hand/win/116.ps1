# limit=200
Click 1126 722; Zz 6; Front; WinShot after; $a=gc $DATA\pc\deck.json -Raw; "keys in beta.10: $(([regex]::Matches($a,'"label"')).Count)"; Words | sls "Version|What's new|New in|updated"; Tap "Deck" 1 TabItem; Zz .8; WinShot deck
