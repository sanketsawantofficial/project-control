# limit=900
Get-CimInstance Win32_OperatingSystem | % { "$($_.Caption) $($_.Version)" }
Get-CimInstance Win32_VideoController | % { "$($_.Name) $($_.CurrentHorizontalResolution)x$($_.CurrentVerticalResolution)" }
Get-ChildItem C:\t -Recurse -File -Include *.exe,*.apk | % { "$($_.Name) $($_.Length) $((Get-FileHash $_.FullName).Hash)" }
"ANDROID_HOME $env:ANDROID_HOME"; Get-ChildItem $env:ANDROID_HOME -Name
Get-WindowsOptionalFeature -Online | ? { $_.FeatureName -match 'Hyper|Virtual' } | % { "$($_.FeatureName) $($_.State)" }
(Get-CimInstance Win32_ComputerSystem).HypervisorPresent
try { Set-DisplayResolution -Width 1920 -Height 1080 -Force } catch { "$_" }
choco install obs-studio -y --no-progress | Select-Object -Last 5
[System.Windows.Forms.Screen]::PrimaryScreen.Bounds
Shot desktop
