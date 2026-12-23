adb logcat -c; T "Scan the QR code" 1 4; P scan; sleep 3; P scan2; W | head -8; adb logcat -d | grep -i -E "$PKG|zxing|decod|barcode" | grep -v EGL_emu | tail -25
