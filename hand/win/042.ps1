Start-Process "C:\Program Files\obs-studio\bin\64bit\obs64.exe" -ArgumentList "--disable-shutdown-check" -WorkingDirectory "C:\Program Files\obs-studio\bin\64bit"; Zz 10
$o=Get-Process obs64; [U]::MoveWindow($o.MainWindowHandle,1290,0,620,700,$true)|out-null; Front; WinShot; Words | sls "OBS|air"
Tap "Close Add a phone"; Tap "Deck"; Zz 1; Tap "Edit deck"; Zz 1.2; Pg edit 38
