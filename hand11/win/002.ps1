# limit=200
$p=Get-Process | ? { $_.Name -like "KreZ-Control-setup*.tmp" } | select -First 1
[U]::SetForegroundWindow($p.MainWindowHandle)|Out-Null; Zz .5; 1..6 | % { if(Get-Process | ? { $_.Name -like "KreZ-Control-setup*.tmp" }) { Shot "s$_" 480 200 960 700; Words $p.Id | sls "Button|Text|Check" ; Keys "{ENTER}"; Zz 4 } }
Zz 6; Shot after; Get-Process | ? MainWindowTitle | % { "$($_.Name) | $($_.MainWindowTitle)" }
