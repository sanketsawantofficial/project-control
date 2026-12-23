Keys "{ENTER}"
$sw=[Diagnostics.Stopwatch]::StartNew(); while(!(App) -or !(App).MainWindowHandle){ if($sw.Elapsed.TotalSeconds -gt 20){break}; Zz 0.1 }; "window after $($sw.Elapsed.TotalSeconds) s"
Zz 3; Shot first; Words
"--- emulator"; & "$env:ANDROID_HOME\emulator\emulator-check.exe" accel hyper-v 2>&1
Get-Content C:\t\sdk.log | Select-String -NotMatch '=' | Select-Object -Last 5
Get-ChildItem "$env:ANDROID_HOME\system-images" -Recurse -Depth 2 -Name
