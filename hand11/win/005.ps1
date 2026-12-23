# limit=300
$b=@(Words | sls "Button.*Next"); $b; Tap "Next: your phone"; Zz 2; WinShot phone; Words | Select -Skip 6; "== tabs"; Tabs 12; Tap "Next" 1 Button; Zz 1.5; WinShot look; Words | Select -Skip 6; "== tabs"; Tabs 14; Tap "Next" 1 Button; Zz 1.5; WinShot try; Words | Select -Skip 6; "== tabs"; Tabs 10
