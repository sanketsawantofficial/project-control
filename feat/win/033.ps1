# limit=100
Get-Process | ? MainWindowTitle | % { "$($_.Name) | $($_.MainWindowTitle)" }; taskkill /f /im Narrator.exe; taskkill /f /im msedge.exe /t | select -First 2; Zz 1; Front; Zz 1; "front: $(FrontName)"; Shot now; Words | select -First 12
