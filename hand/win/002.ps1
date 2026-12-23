# limit=60
$s="$env:ANDROID_HOME\cmdline-tools\latest\bin\sdkmanager.bat"
Start-Process pwsh -WindowStyle Hidden -ArgumentList "-NoProfile","-Command","('y`n'*20) | & '$s' 'emulator' 'platform-tools' 'system-images;android-34;google_apis;x86_64' *> C:\t\sdk.log; 'end' >> C:\t\sdk.log"
"cpus $((Get-CimInstance Win32_Processor).NumberOfLogicalProcessors)  mem $([int]((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory/1GB))"
# As a person: run the Setup file by hand
Start-Process C:\t\b10\KreZ-Control-setup-1.0.0-beta.10.exe
Zz 6; Shot setup1; "front: $(FrontName)"
