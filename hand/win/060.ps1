# limit=300
Front; $null=Tap "Sounds"; Zz .6; function Dlg($f){ Zz 1.5; Set-Clipboard $f; Keys "^v"; Keys "{ENTER}"; Zz 2 }
Tap "Add a sound" 1 Button; Zz 1.2; Shot dialog; Dlg "C:\t\snd\airhorn.wav"; WinShot added; Words | Select -Skip 50 | sls -NotMatch "Start with"
Tap "Add a sound" 1 Button; Dlg "C:\t\snd\broken.mp3"; WinShot broken; Words | Select -Last 12
