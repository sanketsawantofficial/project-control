& $adb devices; Front; Tap "Close Add a phone"; Zz .4; Tap "Add a phone"; Zz 1.2; $e=Find "QR code"; $r=$e.Current.BoundingRectangle; "$r"; QRW
& $adb shell am force-stop com.imarjja.krezcontrol; PGo; & $adb shell input tap 540 1757; Zz 9; PShot scan; WinShot pc
