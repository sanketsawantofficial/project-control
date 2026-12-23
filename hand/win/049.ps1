Front; Chord 0xA2 0xA4 0x50; Zz 1.5; WinShot p1; Obs GetCurrentProgramScene '{}'; Words | sls "Undo|hidden|Text .*,753"
Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait("^%p"); Zz 1.5; WinShot p2;Obs GetCurrentProgramScene '{}'
Tap "Settings"; Zz 1; Pg settings 40
