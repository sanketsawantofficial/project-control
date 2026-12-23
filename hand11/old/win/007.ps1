# limit=300
function B { Words | ? { $_ -match '^(Button|CheckBox|Tab|Edit|ComboBox|RadioButton|List|Slider|Link)' } }
$b=@(Words | sls "^Button" | select -Last 2); $b; $null=Tap "Open my deck" 1 Button; Zz 2; WinShot open; B; "== tabs"; Tabs 40
