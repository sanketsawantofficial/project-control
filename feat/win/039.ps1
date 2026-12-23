# limit=240
Add-Type 'using System.Runtime.InteropServices; public static class Kb { [DllImport("user32.dll")] public static extern short GetAsyncKeyState(int k); public static bool Down(int k){ return (GetAsyncKeyState(k) & 0x8000)!=0; } }'
Front; Zz .5; $null=Tap "Got it"; Tap "Phones" 1 TabItem; Zz 1.2; $null=Tap "Got it"; Tap "Add a phone" 1 Button; Zz 1.2; Tap "Use a web browser" 1; Zz 1.5; Tap "Copy address" 1; Zz .6; WinShot web
$a=Get-Clipboard; "address copied: $($a.Length) letters, https: $($a.StartsWith('https://'))"
Start-Process msedge -ArgumentList "--no-first-run","--no-default-browser-check","--ignore-certificate-errors","--user-data-dir=C:\t\edge2","--window-position=0,0","--window-size=900,1000","--app=$a"; Zz 10; Shot browser
