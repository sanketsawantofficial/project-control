$a="$env:ANDROID_HOME\cmdline-tools\latest\bin\avdmanager.bat"
"no" | & $a create avd -n p -k "system-images;android-34;google_apis;x86_64" -d pixel_5 --force 2>&1 | Select-Object -Last 2
$c=Get-ChildItem "$env:USERPROFILE\.android\avd\p.avd\config.ini","$env:ANDROID_AVD_HOME\p.avd\config.ini","$env:ANDROID_SDK_HOME\.android\avd\p.avd\config.ini" -ErrorAction SilentlyContinue | Select -First 1; "$c"
Add-Content $c "hw.keyboard=yes`nhw.ramSize=3072`nhw.cpu.ncore=2"
Start-Process "$env:ANDROID_HOME\emulator\emulator.exe" -ArgumentList "-avd p -no-window -gpu swiftshader_indirect -no-snapshot -no-boot-anim -camera-back virtualscene -no-metrics" -WindowStyle Hidden -RedirectStandardOutput C:\t\emu.log -RedirectStandardError C:\t\emu.err
$adb="$env:ANDROID_HOME\platform-tools\adb.exe"
$sw=[Diagnostics.Stopwatch]::StartNew(); while($sw.Elapsed.TotalSeconds -lt 150){ if((& $adb shell getprop sys.boot_completed 2>$null) -eq "1"){break}; Zz 3 }; "boot $($sw.Elapsed.TotalSeconds)"
Get-Content C:\t\emu.log -Tail 6; Get-Content C:\t\emu.err -Tail 6
