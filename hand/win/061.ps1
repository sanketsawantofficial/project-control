# limit=300
function Dlg($f){ Zz 1.5; Set-Clipboard $f; Keys "^v"; Keys "{ENTER}"; Zz 2 }
Front; Tap "Play" 2 Button; Zz 1.2; WinShot playbroken; Words | Select -Last 4; Tap "Play" 1 Button; Zz .5; WinShot playing; Obs GetInputList '{}'
Tap "Add a sound" 1 Button; Dlg "C:\t\snd\A very very long sound name that a person downloaded from the internet (1) final FINAL.wav"; Tap "Add a sound" 1 Button; Dlg "C:\t\snd\big.wav"; WinShot big; Words | Select -Last 3
Tap "Add a sound" 1 Button; Zz 1.5; Set-Clipboard '"airhorn.wav" "drums.wav"'; Keys "^v"; Keys "{ENTER}"; Zz 2; if((FrontName) -notlike "KreZ*"){Shot multi; Keys "{ESC}"; Zz .5}; WinShot two; 
Tap "More" 1 Button; Zz .8; WinShot more; Words | Select -Last 14
