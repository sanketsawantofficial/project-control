# limit=300
# The other pages with the keyboard: which things can Tab reach, against which are there
function B { Words | ? { $_ -match '^(Button|CheckBox|TabItem|Edit|ComboBox|RadioButton|Slider|Link|ListItem)' } }
$null=Tap "Got it"; 
foreach($pg in "Home","Sounds","Stats","Routines","Phones","Settings"){ $null=Tap $pg 1 TabItem; Zz 1.3; WinShot $pg; $on=@(B | % { ($_ -split ' \| ',2)[1] -replace ' \[.*$','' -replace ' \(off\)$','' }); $seen=@{}; $first=$null
  1..70 | % { Keys "{TAB}"; Zz .04; $c=$UIA::FocusedElement.Current; $k=$c.Name -replace "`n",' / '; if($k -eq "KreZ Control" -and $seen.Count -gt 3){ return }; $seen[$k]=1 }
  "== $pg : $($on.Count) things, Tab reaches $($seen.Count)"; "not by Tab: " + (($on | ? { !$seen[$_] } | Select -Unique) -join ' ; ') }
