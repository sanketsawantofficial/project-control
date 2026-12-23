# limit=240
function B { Words | ? { $_ -match '^(Button|CheckBox|TabItem|Edit|ComboBox|RadioButton|Slider|Link|ListItem)' } }
foreach($c in "Streaming","Meetings","Gaming","Study"){ "=== $c"; if(!(Find "Meetings")){ $null=Tap "New deck"; Zz 1.2 }; Tap $c; Zz .6; WinShot "card-$c"; Tap "Add this deck" 1 Button; Zz 1.6; WinShot "deck-$c"; B | select -First 40 }
