# limit=300
function B { Words | ? { $_ -match '^(Button|CheckBox|Tab|Edit|ComboBox|RadioButton|List|Slider|Link)' } }
Tap "Pair later: your look"; Zz 1.5; WinShot look; B; "== tabs"; Tabs 16
Tap "Next" 1 Button; Zz 1.5; WinShot try; B; "== tabs"; Tabs 8; Words | sls "Try|key|Panic"
