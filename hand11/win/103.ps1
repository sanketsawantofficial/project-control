# limit=60
Shot now; Get-Process | ? { $_.MainWindowTitle } | % { "$($_.ProcessName) | $($_.MainWindowTitle)" }; Front; Words | ? { $_ -match "Save As|File name|Save logs|Dialog" }; Get-Content "$DATA\pc\*.log" -Tail 6 -ea 0; Get-ChildItem $DATA\pc | select Name,Length,LastWriteTime | ft -auto
