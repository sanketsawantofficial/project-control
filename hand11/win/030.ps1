# limit=290
function Cnt { $p=(Get-Counter '\Processor Information(_Total)\% Processor Utility','\Memory\Available MBytes' -SampleInterval 2).CounterSamples; $t=(gcim Win32_ComputerSystem).TotalPhysicalMemory/1MB; "Windows says: processor {0:N0}%, memory {1:N0}%" -f $p[0].CookedValue, (100-100*$p[1].CookedValue/$t) }
1..3 | % { Cnt; Click 214 461; Zz 1.2; Shot "p$_"; Click 82 594; Zz 1.2; Shot "m$_" }
Click 347 461; Zz 1.2; Shot g
