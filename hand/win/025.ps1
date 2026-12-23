"boot $(& $adb shell getprop sys.boot_completed)"; Front; Tap Back; Zz .6; Tap Back; Zz 1; WinShot qrpage; QR
& $adb shell am start -n com.imarjja.krezcontrol/dev.projectcontrol.deck.MainActivity | Out-Null; Zz 4; PShot open; PWords
PTap "Scan the QR code"; Zz 6; PShot scan; PWords; WinShot after
