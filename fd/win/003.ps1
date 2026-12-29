# limit=200
"=== Join my next call, from a calendar of 39 KB with 300 old meetings first. Now: $((Get-Date).ToUniversalTime().ToString('HH:mm')) UTC"
Front; "[join] $(Try-Key 'Join' 5)"; Shot join
"browser asked to open:"; Get-CimInstance Win32_Process | ? { $_.CommandLine -match 'meet\.google\.com' } | % { ($_.CommandLine -replace '.*?(https://meet[^ "]*).*','$1') } | Select -Unique
Get-Process msedge,chrome,firefox -EA SilentlyContinue | Stop-Process -Force; Zz 1
Front; Tap "Settings"; Zz 1; Tap "Other apps"; Zz 1.5; WinShot settings; Words | ? { $_ -match 'events|Last read|Couldn' }
