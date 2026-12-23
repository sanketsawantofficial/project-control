# limit=290
Start-Process C:\second\pc\target\release\deck-app.exe; Zz 6; Front; Zz 1
Get-Process chrome -ErrorAction SilentlyContinue | ? { $_.Path } | Stop-Process -Force; Zz 1
$c="C:\Program Files\Google\Chrome\Application\chrome.exe"
Start-Process $c -ArgumentList "--ignore-certificate-errors","--test-type","--no-first-run","--no-default-browser-check","--user-data-dir=C:\t\ch","--window-size=430,820","--window-position=0,60","--app=https://10.1.0.100:8780/"; Zz 9
function Cnt { $p=(Get-Counter '\Processor Information(_Total)\% Processor Utility','\Memory\Available MBytes' -SampleInterval 2).CounterSamples; $t=(gcim Win32_ComputerSystem).TotalPhysicalMemory/1MB; "Windows says: processor {0:N0}%, memory {1:N0}%" -f $p[0].CookedValue, (100-100*$p[1].CookedValue/$t) }
1..4 | % { Cnt; Shot "n$_" }
Click 214 461; Zz 1.2; Shot p; Click 82 594; Zz 1.2; Shot m
# A load: every core busy for 20 s
$j=1..([Environment]::ProcessorCount) | % { Start-Process -PassThru -WindowStyle Hidden powershell '-NoProfile -Command "$e=(Get-Date).AddSeconds(16); while((Get-Date) -lt $e){}"' }; Zz 7; Cnt; Shot busy
