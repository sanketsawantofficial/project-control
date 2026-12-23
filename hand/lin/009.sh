adb shell am force-stop $PKG; go 3; P cold1; sleep 6; P cold1late; adb shell input keyevent HOME; sleep 1; go 2; P warm; T "See a sample"; adb shell am force-stop $PKG; go 3; P cold2
T "Get started"; P hand; T "Left hand"; T "Large"; T "While live"; T "Buzz when"; P hand2; W; T Continue 1 2; P pair; T "No Wi-Fi" 1 2; P usb; W
