# limit=300
$x=Get-Process | ? { $_.MainWindowTitle -like "Setup - KreZ*" } | select -first 1; [U]::SetForegroundWindow($x.MainWindowHandle)|Out-Null; Zz .4; FrontName; Click 1126 722; Zz 1.5; Words $x.Id | select -first 14; Shot i1; Click 1126 722; Zz 7; Words $x.Id | select -first 14; Shot i2
