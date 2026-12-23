# limit=200
Front; Tap "Streaming" 1 CheckBox; Zz .4; Tap "Sounds" 1 CheckBox; Zz .4; Tap "Next: your apps"; Zz 5; WinShot apps; Words | Select -Skip 18 | Select -First 40
if(Find "Find it for me"){Tap "Find it for me"; Zz 4; WinShot found}
Tap "Next: your phone"; Zz 1.5; WinShot phone; Words | Select -Skip 18 | Select -First 24; Tap "Pair later: your look"; Zz 1; Tap "Next: your decks"; Zz 1; WinShot decks; Tap "Open my deck"; Zz 1.5; WinShot deck; Words | sls "Tab|Button" | Select -Skip 10
