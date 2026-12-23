Front; Get-NetConnectionProfile | % { "$($_.Name) $($_.NetworkCategory)" }; Set-NetConnectionProfile -NetworkCategory Private; Zz 3
Tap "Got it"; Zz .8; WinShot private; Words | sls "public|private"; QRW
PGo; & $adb shell input tap 540 1757; Zz 6; PShot scan; PWords
