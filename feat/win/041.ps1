# limit=280
Add-Type 'using System.Runtime.InteropServices; public static class Kb { [DllImport("user32.dll")] public static extern short GetAsyncKeyState(int k); public static bool Down(int k){ return (GetAsyncKeyState(k) & 0x8000)!=0; } }'
Get-CimInstance Win32_Process -Filter "Name='msedge.exe'" | ? { $_.CommandLine -like '*C:\t\edge2*' } | % { Stop-Process -Id $_.ProcessId -Force -EA SilentlyContinue }
Front; Zz .5; Hover 1060 640; Zz .2; Wheel 1061 641 -12; Zz .6; WinShot web1
Tap "Use a web browser" 1; Zz 1.5; Hover 1060 640; Zz .2; Wheel 1061 641 -12; Zz .6; WinShot web2; Tap "Copy address" 1; Zz .6
$a="$(Get-Clipboard)"; "address copied: $($a.Length) letters, https: $($a.StartsWith('https://'))"
if($a.StartsWith('https://')){
Start-Process msedge -ArgumentList "--no-first-run","--no-default-browser-check","--ignore-certificate-errors","--force-renderer-accessibility","--user-data-dir=C:\t\edge2","--window-position=0,0","--window-size=900,900","--app=$a"; Zz 12; Shot browser
foreach($p in Get-Process msedge | ? { $_.MainWindowHandle -ne 0 }){ Words $p.Id | Select -First 60 | % { $_ -replace 'https://\S+','(address)' } } }
