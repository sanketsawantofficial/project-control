# limit=200
Add-Type 'using System.Runtime.InteropServices; public static class Kb { [DllImport("user32.dll")] public static extern short GetAsyncKeyState(int k); public static bool Down(int k){ return (GetAsyncKeyState(k) & 0x8000)!=0; } }'
$e=Get-Process msedge | ? { $_.MainWindowTitle -like 'Check*' } | Select -First 1; "browser: $($e.MainWindowTitle)"
[U]::keybd_event(0x12,0,0,[IntPtr]::Zero); [U]::keybd_event(0x12,0,2,[IntPtr]::Zero); [U]::SetForegroundWindow($e.MainWindowHandle)|Out-Null; Zz .5
Keys "{F5}"; Zz 8; Click 106 164; Zz 1
function St { "ctrl down: $([Kb]::Down(0x11))  f9 down: $([Kb]::Down(0x78))" }
"-- held while OBS sends news (scenes change twice)"
[U]::SetCursorPos(378,408)|Out-Null; Zz .1; [U]::mouse_event(1,1,0,0,[IntPtr]::Zero); Zz .1; [U]::mouse_event(2,0,0,0,[IntPtr]::Zero); Zz .8; "held: $(St)"
$null=Obs SetCurrentProgramScene '{"sceneName":"BRB"}'; Zz 1; $null=Obs SetCurrentProgramScene '{"sceneName":"Gameplay"}'; Zz 1; "held on: $(St)"
[U]::mouse_event(4,0,0,0,[IntPtr]::Zero); Zz .6; "let go: $(St)"; (Words $e.Id | ? { $_ -like 'Text 450,8*' }) -join ' '
Shot browser 0 0 900 900; Front; Tap "Deck" 1 TabItem; Zz 1.5; WinShot deck; Tap "Home" 1 TabItem; Zz 1.5; WinShot home
