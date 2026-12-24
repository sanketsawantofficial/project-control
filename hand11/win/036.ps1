# limit=200
$t=(gcim Win32_ComputerSystem).TotalPhysicalMemory/1MB
1..5 | % { $p=(Get-Counter '\Processor Information(_Total)\% Processor Time','\Memory\Available MBytes' -SampleInterval 2).CounterSamples; $g=((Get-Counter '\GPU Engine(*)\Utilization Percentage').CounterSamples | ? CookedValue -gt 0.1 | group { ($_.InstanceName -replace '^pid_\d+_','') } | % { ($_.Group | measure CookedValue -Sum).Sum } | measure -Maximum).Maximum; "Windows: processor time {0:N0}%, memory {1:N0}%, busiest graphics engine {2:N0}%" -f $p[0].CookedValue, (100-100*$p[1].CookedValue/$t),$g; Shot "n$_" }
