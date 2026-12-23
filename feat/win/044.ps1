# limit=200
Add-Type 'using System.Runtime.InteropServices; public static class Kb { [DllImport("user32.dll")] public static extern short GetAsyncKeyState(int k); public static bool Down(int k){ return (GetAsyncKeyState(k) & 0x8000)!=0; } }'
$e=Get-Process msedge | ? { $_.MainWindowTitle -like 'Check*' } | Select -First 1; "browser: $($e.MainWindowTitle)"
[U]::keybd_event(0x12,0,0,[IntPtr]::Zero); [U]::keybd_event(0x12,0,2,[IntPtr]::Zero); [U]::SetForegroundWindow($e.MainWindowHandle)|Out-Null; Zz .5
Click 106 164; Zz 1; Shot pc 0 0 900 900
function St { "ctrl down: $([Kb]::Down(0x11))  f9 down: $([Kb]::Down(0x78))" }
"before: $(St)"
[U]::SetCursorPos(378,408)|Out-Null; Zz .1; [U]::mouse_event(1,1,0,0,[IntPtr]::Zero); Zz .1; [U]::mouse_event(2,0,0,0,[IntPtr]::Zero); Zz 1; "held 1 s: $(St)"; Shot held 0 0 900 900; Zz 2; "held 3 s: $(St)"; [U]::mouse_event(4,0,0,0,[IntPtr]::Zero); Zz .6; "let go: $(St)"
"-- shut down, once then again"
Click 522 408; Zz 1.5; Shot off1 0 0 900 900; Words $e.Id | ? { $_ -like 'Text*' -or $_ -like '*Shut*' } | Select -Last 8 | % { $_ -replace 'https://\S+','(address)' }
Click 522 408; Zz 1.5; Shot off2 0 0 900 900; Words $e.Id | ? { $_ -like 'Text*' -or $_ -like '*Shut*' } | Select -Last 8 | % { $_ -replace 'https://\S+','(address)' }
Zz 17; cmd /c "shutdown /a 2>&1"; "still here: $(Get-Date -Format HH:mm:ss)"
"-- stop sounds"; Click 260 164; Zz 1; Click 522 408; Zz 1; Shot apps 0 0 900 900
