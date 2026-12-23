adb shell pm clear $PKG; adb shell pm grant $PKG android.permission.CAMERA; go 4; T "Get started"; T "Continue" 1 1.5; T "Scan the QR code" 1 8; P used; W; KS pc
