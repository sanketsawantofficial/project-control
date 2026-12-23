# limit=290
Tap "Copy address"; Zz .5; $u=Get-Clipboard; "address: $($u.Substring(0,30))… $($u.Length) letters"
$c=@("C:\Program Files\Google\Chrome\Application\chrome.exe","C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe") | ? { Test-Path $_ } | select -First 1
Start-Process $c -ArgumentList "--ignore-certificate-errors","--no-first-run","--no-default-browser-check","--user-data-dir=C:\t\ch","--window-size=430,820","--window-position=0,60","--app=$u"; Zz 9; Shot pair; Words | select -Last 20
