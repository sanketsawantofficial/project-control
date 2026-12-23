# limit=300
Front; Tap "Starting and updates" 1 Button; Zz 1; WinShot upd; Words | Select -Skip 40
Tap "Deck" 1; Zz 1; Tap "Edit deck"; Zz 1.5; WinShot ed; Words | sls "Button|Tab|Edit" | Select -Skip 18
Get-ChildItem $DATA -Recurse -File | % { "$($_.FullName) $($_.Length)" }
