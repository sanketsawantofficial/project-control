# limit=200
function B { Words | ? { $_ -match '^(Button|CheckBox|Edit|ComboBox|RadioButton|Slider|Link|ListItem)' } }
Get-Process msedge -EA 0 | Stop-Process -Force; Front; Zz .3; Tap "Edit deck" 1 Button; Zz 1.5; Tap "New deck" 1 Button; Zz 1.2; WinShot newdeck; B | select -First 60
Tap "Editing" 1 Button; Zz 1.6; WinShot editing; B | select -First 40
