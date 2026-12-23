& $adb shell settings put global hide_error_dialogs 1; & $adb shell input tap 340 1254; Zz 1; Front; QR; PTap "Scan the QR code"; Zz 7; PShot scan; PWords; WinShot after; Words | sls phone
