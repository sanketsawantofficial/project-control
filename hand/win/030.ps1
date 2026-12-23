& $adb emu kill | Out-Null; Obs StopVirtualCam '{}' SetVideoSettings '{"baseWidth":1280,"baseHeight":720,"outputWidth":640,"outputHeight":360,"fpsNumerator":10,"fpsDenominator":1}' SetCurrentProgramScene '{"sceneName":"Gameplay"}' RemoveScene '{"sceneName":"QR"}'
pip install -q grpcio 2>&1 | Select -Last 1
Zz 4; Start-Process "$env:ANDROID_HOME\emulator\emulator.exe" -ArgumentList "-avd p -no-window -gpu swiftshader_indirect -no-snapshot -no-boot-anim -no-audio -camera-back virtualscene -no-metrics -grpc 8554" -WindowStyle Hidden -RedirectStandardOutput C:\t\emu.log -RedirectStandardError C:\t\emu.err
Front; Tap "iPhone or tablet"; Zz 1; WinShot browser; Words | Select -Skip 38
