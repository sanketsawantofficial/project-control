& $adb install -r C:\t\apk\KreZ-Control-android-1.0.0-beta.10.apk
& $adb shell monkey -p com.imarjja.krezcontrol -c android.intent.category.LAUNCHER 1 | Out-Null; Zz 5; PShot first; PWords
PTap "Get started"; Zz 2; PShot second; PWords
