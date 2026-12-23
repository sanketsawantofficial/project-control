# limit=230
& $adb emu kill; 
Obs CreateScene '{"sceneName":"QR"}' CreateInput '{"sceneName":"QR","inputName":"qrimg","inputKind":"image_source","inputSettings":{"file":"C:/t/qr.png"}}' SetCurrentProgramScene '{"sceneName":"QR"}' StartVirtualCam '{}' GetVirtualCamStatus '{}'
Zz 6; & "$env:ANDROID_HOME\emulator\emulator.exe" -webcam-list 2>&1 | Select -Last 4
Start-Process "$env:ANDROID_HOME\emulator\emulator.exe" -ArgumentList "-avd p -no-window -gpu swiftshader_indirect -no-snapshot -no-boot-anim -camera-back webcam0 -no-metrics" -WindowStyle Hidden -RedirectStandardOutput C:\t\emu.log -RedirectStandardError C:\t\emu.err
