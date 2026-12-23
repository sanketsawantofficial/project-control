Front; Tap "Got it"; Zz .5; Tap "Deck"; Zz 1.5; WinShot deck; Words | Select -Skip 40; Obs GetSceneList '{}' GetInputList '{}'; Get-ChildItem $DATA -Name; Get-Content "$DATA\deck.json" -Raw | % { $_.Substring(0,[math]::Min(3000,$_.Length)) }
"boot $(& $adb shell getprop sys.boot_completed)"
