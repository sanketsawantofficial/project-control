# limit=240
Add-Type 'using System.Runtime.InteropServices; public static class Kb { [DllImport("user32.dll")] public static extern short GetAsyncKeyState(int k); public static bool Down(int k){ return (GetAsyncKeyState(k) & 0x8000)!=0; } }'
$e=Get-Process msedge | ? { $_.MainWindowTitle -like 'Check*' } | Select -First 1; "browser: $($e.MainWindowTitle)"
function EF { [U]::keybd_event(0x12,0,0,[IntPtr]::Zero); [U]::keybd_event(0x12,0,2,[IntPtr]::Zero); [U]::SetForegroundWindow($e.MainWindowHandle)|Out-Null; Zz .5 }
function Said { (Words $e.Id | ? { $_ -like 'Text 450,8*' }) -join ' ' }
function St { "ctrl down: $([Kb]::Down(0x11))  f9 down: $([Kb]::Down(0x78))" }
EF; "-- OBS page: BRB, then Last scene"; Click 49 164; Zz .8; Click 233 264; Zz 1.5; "scene: $(Obs GetCurrentProgramScene)"; Said; Click 378 264; Zz 1.5; "scene: $(Obs GetCurrentProgramScene)"; Said
"-- PC page"; Click 106 164; Zz 1
"before: $(St)"
[U]::SetCursorPos(378,408)|Out-Null; Zz .1; [U]::mouse_event(1,1,0,0,[IntPtr]::Zero); Zz .1; [U]::mouse_event(2,0,0,0,[IntPtr]::Zero); Zz 1; "held 1 s: $(St)"; Shot held 0 0 900 900; Zz 3; "held 4 s: $(St)"; [U]::mouse_event(4,0,0,0,[IntPtr]::Zero); Zz .6; "let go: $(St)"; Said
"-- shut down: held, then held again"
function HoldOn($x,$y){ [U]::SetCursorPos($x,$y)|Out-Null; Zz .1; [U]::mouse_event(1,1,0,0,[IntPtr]::Zero); Zz .1; [U]::mouse_event(2,0,0,0,[IntPtr]::Zero); Zz 1.1; [U]::mouse_event(4,0,0,0,[IntPtr]::Zero) }
HoldOn 522 408; Zz 1; Shot off1; Said
HoldOn 522 408; Zz 1; Shot off2 0 0 900 900; Said
Zz 17; cmd /c "shutdown /a 2>&1"; "still here: $(Get-Date -Format HH:mm:ss)"
"-- stop sounds"; Click 260 164; Zz 1; Click 522 408; Zz 1; Said; Shot apps 0 0 900 900
"-- an app's deck"; Start-Process notepad; Zz 4; Shot notepad; Words $e.Id | ? { $_ -like 'ComboBox*' }; Get-Process notepad -EA 0 | Stop-Process -Force; Zz 8; Words $e.Id | ? { $_ -like 'ComboBox*' }; Shot after
Get-Content C:\t\b46.txt | Select -Last 2
