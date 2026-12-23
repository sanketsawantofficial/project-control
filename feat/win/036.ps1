# limit=200
function B { Words | ? { $_ -match '^(Button|CheckBox|Edit|ComboBox|RadioButton|Slider|Link|ListItem|TabItem)' } | ? { ($_ -split ' ')[1] -match '^\d+,(2[5-9]\d|[3-9]\d\d)' -and [int]((($_ -split ' ')[1] -split ',')[0]) -gt 560 } }
Front; foreach($c in "Meetings","Editing","Gaming","Scores"){ if(!(Find "Start empty")){ $null=Tap "New deck" 1 Button; Zz 1.2 }
 $e=Find $c 1 Button; if($e){ $e.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke(); Zz 1.6; "=== $c"; WinShot "deck-$c"; B | % { ($_ -split ' \| ',2)[1] } | select -First 34 } else { "none: $c" } }
